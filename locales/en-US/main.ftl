app-name = Text³
menu-file = File
file-open = Open…
file-save = Save
status-tabs = { $count ->
    [one] One tab
   *[other] { $count } tabs
    }
error-open = Could not open { $name }.
menu-edit = Edit
file-new = New Tab
file-save-as = Save As…
edit-undo = Undo
edit-redo = Redo
edit-select-all = Select All
untitled = Untitled
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Ln { $line }, Col { $column }
status-selections = { $count ->
    [one] 1 selection
   *[other] { $count } selections
    }
status-saved = Saved { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 with BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Mixed line endings
editor-accessible-name = Text editor
button-save = Save
button-dont-save = Don’t Save
button-cancel = Cancel
button-apply = Apply
button-ok = OK
button-overwrite = Overwrite
button-save-as = Save As…
dialog-unsaved-title = Save changes to { $name }?
dialog-unsaved-body = Your changes will be lost if you don’t save them.
dialog-conflict-title = { $name } changed on disk
dialog-conflict-body = Another program modified this file after you opened it. Overwriting replaces those changes.
dialog-readonly-title = { $name } is read-only
dialog-readonly-body = Save a copy under a different name instead.
error-open-encoding = { $name } is not UTF-8 or UTF-16 text. It was not opened, so its contents are unchanged. Use File > Reopen with Encoding to choose its encoding.
error-save = Could not save { $name }: { $reason }
menu-window = Window
edit-cut = Cut
edit-copy = Copy
edit-paste = Paste
app-quit = Quit Text³
app-hide = Hide Text³
app-hide-others = Hide Others
app-show-all = Show All
window-minimize = Minimize
window-zoom = Zoom
status-recovered = Restored unsaved changes from the last session
status-recovery-failed = Could not save a recovery copy: { $reason }
status-hot-exit-failed = Could not keep unsaved changes for the next start ({ $reason }); asking about them instead.
status-hot-exit-too-large = { $name } is too large to keep for the next start; asking about it instead.
# Windows shows this under Text³'s name on the sign-out, restart or shutdown
# screen while Text³ writes unsaved changes to disk so they come back at the
# next start (a few seconds at most). Keep it short.
end-session-saving = Keeping unsaved changes for the next start
# Status bar after Quit while unsaved text is still being written for the next start (hot exit).
# Text³ closes by itself when this is done; nothing is lost.
quit-waiting-unsaved = Text³ quits when your unsaved changes are kept for the next start.
# Status bar after Quit while the local history copy of a just-saved file is still being written.
# $name is a file name. Quitting again skips that copy; the file itself is already saved.
quit-waiting-history = Text³ quits when { $name } is in local history. Quit again to quit now.
# Status bar after Quit while clearing local history still finishes in the background. Quitting again stops waiting.
quit-waiting-history-clear = Text³ quits when local history is cleared. Quit again to quit now.
status-restored-changed = { $name } changed on disk after your unsaved changes were kept. Your text is in the tab; the file was not touched.
status-restored-missing = { $name } is no longer on disk. Its unsaved text is kept in the tab; saving creates the file again.
edit-duplicate-line = Duplicate Line
edit-delete-line = Delete Line
edit-join-lines = Join Lines
edit-move-line-up = Move Line Up
edit-move-line-down = Move Line Down
file-close-tab = Close Tab
file-reopen-tab = Reopen Closed Tab
window-next-tab = Next Tab
window-prev-tab = Previous Tab
tab-close = Close tab
tab-missing-on-disk = Not found on disk
tab-read-only = Read-only
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Scroll tabs left
tabs-scroll-right = Scroll tabs right
edit-find = Find…
edit-find-next = Find Next
edit-find-prev = Find Previous
edit-replace = Replace…
find-placeholder = Find
replace-placeholder = Replace with
find-match-case = Match case
find-whole-word = Whole word
find-regex = Regular expression
find-no-results = No results
find-count = { $total ->
    [one] 1 match
   *[other] { $total } matches
    }
find-count-current = { $current } of { $total }
find-prev = Previous match
find-next = Next match
find-close = Close find
folder-close = Close folder search
replace-one = Replace
replace-all = Replace All
status-replaced = { $count ->
    [one] Replaced 1 match
   *[other] Replaced { $count } matches
    }
language-plain = Plain Text
menu-view = View
app-settings = Settings…
menu-zoom = Zoom
view-zoom-in = Zoom In
view-zoom-out = Zoom Out
view-zoom-reset = Actual Size
settings-title = Settings
settings-font-size = Font size
# Number box in Settings › Appearance, beside “Font size”. $size is the size in typographic points; write the unit the way fonts are measured in your language.
settings-font-size-value = { $size } pt
settings-tab-width = Tab width
settings-insert-spaces = Insert spaces when pressing Tab
settings-theme = Theme
settings-theme-system = Match system
settings-theme-system-detail = Follows your system’s light, dark and high-contrast settings.
settings-theme-open-folder = Open Themes Folder
settings-theme-import = Import theme…
settings-theme-import-hint = Choose a TextMate .tmTheme or a VS Code colour theme .json. It is converted once into a .theme file in the themes folder.
settings-theme-import-done = Imported as { $file }. Colours: { $colours }. Settings not used: { $dropped }.
settings-theme-import-failed = Could not import { $name }: { $reason }
settings-theme-import-too-large = The file is larger than 1 MiB.
settings-theme-import-invalid = The file is not a TextMate .tmTheme or a VS Code colour theme.
settings-theme-import-no-colours = The theme has no colours Text³ can use.
settings-theme-import-no-folder = There is no settings folder.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Show arrows to scroll the tabs
settings-tab-scroll-arrows-detail = The arrows appear at the left of the tabs when not all tabs fit.
settings-theme-folder-failed = The themes folder could not be opened: { $reason }
settings-theme-light = Light
settings-theme-dark = Dark
settings-restore-session = Reopen files from the last session
settings-hot-exit = Remember unsaved changes on exit
settings-hot-exit-detail = Quit without being asked about each unsaved tab. Unsaved and untitled tabs come back with their text at the next start, even when reopening the last session’s files is off. Closing a single tab still asks.
settings-auto-save = Save files automatically
settings-auto-save-detail = Saves a file that already has a name when you leave its tab or the window, and after a short pause in typing. A file that changed on disk is never replaced.
settings-language = Language
settings-language-system = Match system
settings-language-note = Language changes apply after restarting Text³.
settings-save-failed = Could not save settings: { $reason }
tools-export-settings = Export Settings…
tools-import-settings = Import Settings…
settings-file-filter = Text³ settings
settings-exported = Settings exported.
settings-exported-macros = Settings exported. Macros include the text typed while recording them.
settings-export-failed = Settings not exported: { $reason }
settings-import-failed = Settings not imported: { $reason }
settings-import-other = the file is damaged or is not an exported settings file
settings-import-newer = the file was exported by a later version of Text³
settings-import-macros-full = there would be too many macros
settings-import-same = These settings are already in use.
settings-import-title = Import settings?
settings-import-button = Import
settings-import-changes = Settings that change: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = and { $count } more
settings-import-shortcuts = Shortcuts that change: { $count }
settings-import-themes = Themes: { $added } added, { $replaced } replaced
settings-import-languages = Languages: { $added } added, { $replaced } replaced
settings-import-recipes = Recipes: { $added } added, { $replaced } replaced
settings-import-macros = Macros: { $added } added, { $replaced } replaced
settings-import-note = Nothing is deleted. It contains only data. No code is run.
settings-import-backup = The present settings are first saved as { $file }. To go back, import that file. Items that were added stay.
settings-import-no-backup = the present settings could not be saved first: { $reason }
settings-import-left = { $reason }. Changed already: { $items }
settings-imported = Settings imported.
settings-value-on = On
settings-value-off = Off
view-command-palette = Command Palette…
palette-placeholder = Type a command
view-markdown-source = Markdown Source
view-markdown-split = Markdown Source and Preview
view-markdown-preview = Markdown Preview
preview-too-large = This document is too large to preview.
preview-mermaid-unsupported-type = Diagram type not supported; showing source.
preview-mermaid-unsupported-syntax = Diagram uses syntax that cannot be drawn; showing source.
preview-mermaid-too-large = Diagram is too large to draw; showing source.
menu-tools = Tools
menu-encoding = Encoding
menu-format = Format & Validate
menu-clean-lines = Sort & Clean Lines
menu-case = Convert Case
menu-convert = Convert
menu-line-endings = Line Endings
menu-indentation = Indentation
menu-compare = Compare
menu-macros = Macros
menu-folding = Folding
menu-panes = Panes
menu-lines = Lines
menu-cursors = Multiple Cursors
menu-record-macro = Record Macro
menu-stop-macro = Stop Recording Macro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Validate JSON
tools-json-format = Format JSON
tools-json-minify = Minify JSON
tools-sort-lines = Sort Lines
tools-sort-lines-desc = Sort Lines Descending
tools-sort-lines-natural = Sort Lines in Natural Order
tools-sort-lines-ignoring-case = Sort Lines Ignoring Case
tools-unique-lines = Remove Duplicate Lines
tools-trim-trailing = Trim Trailing Whitespace
tools-upper-case = Upper Case
tools-lower-case = Lower Case
tools-title-case = Title Case
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 Encode
tools-base64-decode = Base64 Decode
tools-url-encode = URL Encode
tools-url-decode = URL Decode
tools-timestamp-utc = Convert Timestamp (UTC)
tools-timestamp-local = Convert Timestamp (Local)
tools-uuid-insert = Insert UUID
tools-base64-error = Not valid Base64: unexpected character at position { $position }
tools-base64-not-text = Decoded Base64 is not valid UTF-8 text
tools-url-error = Not valid percent-encoding at position { $position }
tools-timestamp-error = Not a Unix timestamp or ISO 8601 date
tools-convert-partial = { $count ->
    [one] 1 selection could not be converted; nothing changed
   *[other] { $count } selections could not be converted; nothing changed
}
tools-too-large = Selection is too large to convert (limit 10 MB)
tools-timestamp-done = Converted using { $zone }
tools-zone-local = local time (UTC{ $offset })
tools-to-lf = Convert Line Endings to LF
tools-to-crlf = Convert Line Endings to CRLF
tools-indent-default = Use Default Indentation
tools-indent-spaces = Indent Using Spaces
tools-indent-tabs = Indent Using Tabs
tools-indent-width-2 = Tab Width: 2
tools-indent-width-4 = Tab Width: 4
tools-indent-width-8 = Tab Width: 8
tools-indent-to-spaces = Convert Indentation to Spaces
tools-indent-to-tabs = Convert Indentation to Tabs
tools-indent-settings = Indentation Settings…
# “Syntax language” is the programming or markup language used for highlighting
# and comments in one tab (Python, Markdown, Plain Text). It is not the
# interface language (Settings › Language) and not the spelling language.
tools-choose-language = Choose Syntax Language…
tools-open-link = Open Link…
tools-json-valid = JSON is valid
tools-done = Done. Undo reverts it.
tools-no-change = Nothing to change
tools-json-error = Invalid JSON at line { $line }, column { $column }: { $reason }
json-reason-unterminated-string = unterminated string
json-reason-invalid-u-escape = invalid \u escape
json-reason-invalid-escape = invalid escape
json-reason-control-character-in-string = control character in string
json-reason-invalid-number = invalid number
json-reason-unexpected-character = unexpected character
json-reason-unexpected-content-after-the-value = unexpected content after the value
json-reason-unexpected-comma = unexpected comma
json-reason-expected-a-string-key = expected a string key
json-reason-expected = expected ‘:’
json-reason-expected-or-a-closing-bracket = expected ‘,’ or a closing bracket
json-reason-expected-a-value = expected a value
json-reason-empty-document = empty document
json-reason-unexpected-end-of-input = unexpected end of input
json-reason-too-deeply-nested-to-format = too deeply nested to format
tools-compare = Compare with Tab…
compare-need-two = Open another tab to compare with.
compare-pick-placeholder = Compare { $name } with
compare-count = { $count ->
    [0] No differences
    [one] 1 change
   *[other] { $count } changes
    }
compare-to-left = Copy this change to the left
compare-to-right = Copy this change to the right
compare-stale = A document changed during the comparison. The comparison was refreshed; try again.
view-structured = Structured View (CSV, JSON, XML, YAML)
csv-delimiter = Delimiter
csv-delimiter-comma = Comma
csv-delimiter-semicolon = Semicolon
csv-delimiter-tab = Tab
csv-delimiter-pipe = Pipe
csv-rows = { $count ->
    [one] 1 row
   *[other] { $count } rows
    }
csv-unterminated = Unterminated quote starting on line { $line }
csv-truncated = Showing the first 200,000 rows
csv-edit-cell = Edit Cell
csv-insert-row-below = Insert Row Below
csv-delete-row = Delete Row
csv-read-only = Read-only file: the grid can’t be edited
json-more = … { $count } more
json-edit-value = Edit Value
json-rename-key = Rename Key
json-add-after = Add After
json-add-inside = Add Inside
json-delete-node = Delete
json-read-only = Read-only file: the tree can’t be edited
json-invalid-value = Not a valid JSON value
json-duplicate-key = The object already has a key with this name
xml-edit-value = Edit Value
xml-edit-text = Edit Text
xml-rename = Rename
xml-add-attribute = Add Attribute
xml-add-child = Add Child
xml-add-after = Add After
xml-delete = Delete
xml-invalid-name = Not a valid XML name
xml-duplicate-attribute = The element already has an attribute with this name
xml-not-well-formed = This change would make the XML invalid
yaml-not-preserved = This change would alter other parts of the YAML
yaml-key-too-long = A key can be at most 1024 characters long
yaml-read-only-flow = Flow style (written inside brackets) can’t be edited in the tree yet
yaml-read-only-anchor = Values with an anchor (&) can’t be edited in the tree
yaml-read-only-tag = Values with a tag (!) can’t be edited in the tree
yaml-read-only-alias = Aliases (*) can’t be edited in the tree
yaml-read-only-block-scalar = Block text (| or >) can’t be edited in the tree yet
yaml-read-only-complex-key = Complex keys can’t be edited in the tree
yaml-read-only-document = Only the first document can be edited in the tree
yaml-read-only-layout = This entry shares its lines with other content, so it can’t be changed here
yaml-read-only-only-child = The only entry can’t be removed
dialog-open-link-title = Open this link in your web browser?
dialog-open-mail-title = Open this address in your mail program?
dialog-open-link-host = Goes to: { $host }
button-open = Open
link-blocked = This kind of link is not opened, for safety.
open-link-none = No web or mail address at the cursor.
link-not-found = Linked file not found: { $target }
enc-windows-1252 = Western European
enc-iso-8859-15 = Western European
enc-windows-1250 = Central European
enc-iso-8859-2 = Central European
enc-windows-1251 = Cyrillic
enc-koi8-r = Cyrillic
enc-windows-1253 = Greek
enc-windows-1254 = Turkish
enc-windows-1255 = Hebrew
enc-windows-1256 = Arabic
enc-windows-1257 = Baltic
enc-windows-874 = Thai
enc-shift_jis = Japanese
enc-euc-jp = Japanese
enc-gb18030 = Chinese, Simplified
enc-big5 = Chinese, Traditional
enc-euc-kr = Korean
file-reopen-encoding = Reopen with Encoding…
file-save-encoding = Save with Encoding…
encoding-reopen-title = Reopen with Encoding
encoding-save-title = Save with Encoding
encoding-not-exact = This encoding cannot open the file without changing it: { $reason }
encoding-unencodable = “{ $character }” cannot be saved as { $encoding }. Choose another encoding or change the text; nothing was written.
encoding-save-first = Save or undo your changes before reopening with another encoding.
image-remote = Remote images are not loaded.
image-blocked = Only images in this document’s folder are shown.
image-unsupported = Unsupported image format.
image-too-large = Image is too large to show.
image-unreadable = Image could not be read.
settings-theme-high-contrast = High contrast dark
settings-theme-high-contrast-light = High contrast light
view-fold = Fold
view-unfold = Unfold
view-unfold-all = Unfold All
settings-shortcuts = Keyboard shortcuts
settings-keymap-preset = Preset
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Change
settings-shortcut-reset = Reset
settings-shortcut-press = Press a shortcut… (Esc cancels)
settings-shortcut-moved = Shortcut moved from:
edit-find-in-folder = Find in Folder…
folder-search-placeholder = Find in folder
folder-search-ignored = Search ignored files
folder-search-ignored-detail = Also searches what .gitignore names and build folders such as target. Hidden files are still skipped.
folder-search-ignored-count = Ignored items not searched: { $count }
folder-search-run = Search
folder-search-stop = Stop
folder-search-no-folder = Choose folder
folder-search-summary = { $count ->
    [one] 1 match
   *[other] { $count } matches
    } in { $files ->
    [one] 1 file
   *[other] { $files } files
    }
app-check-updates = Check for Updates…
update-checking = Checking for updates…
update-up-to-date = Text³ { $version } is the newest version.
update-no-releases = No Text³ releases have been published yet.
update-failed = Could not check for updates: { $reason }
update-invalid = unexpected response
update-available-title = Text³ { $version } is available
update-available-body = Open the download page to get it. Text³ does not download or install anything by itself.
update-open-page = Open Download Page
update-later = Later
settings-check-updates = Check for updates
settings-check-updates-detail = Asks github.com once a day for the newest build on this channel. Nothing else is sent.
first-run-check-updates = Check for updates once a day
first-run-check-updates-detail = Asks github.com for the newest release. Nothing else is sent. You can change this later in Settings › General.
first-run-check-updates-nightly-detail = Checks for nightly builds, which are made from every change and are not tested like releases. Asks github.com once a day. Nothing else is sent. You can change this later in Settings › General.
settings-updates-off = Off
settings-updates-stable = Stable releases
settings-updates-nightly = Nightly builds
settings-updates-nightly-detail = Nightly builds are made from every change and are not tested like releases. Asks github.com once a day. Nothing else is sent.
update-status-available = Text³ { $version } is available
update-status-nightly = A newer nightly build is available ({ $date })
update-nightly-title = A newer nightly build is available
update-nightly-body = Built on { $date }. Open the download page to get it. Text³ does not download or install anything by itself.
file-local-history = Local History…
menu-local-history = Local History
file-clear-history = Clear Local History…
history-title = Local history of { $name }
history-open = Open
history-restore = Restore
history-empty = No saved versions yet. A copy is kept each time you save.
history-unreadable = This version could not be read.
history-just-now = Just now
history-minutes-ago = { $count ->
    [one] 1 minute ago
   *[other] { $count } minutes ago
    }
history-hours-ago = { $count ->
    [one] 1 hour ago
   *[other] { $count } hours ago
    }
history-days-ago = { $count ->
    [one] 1 day ago
   *[other] { $count } days ago
    }
history-purge-title = Delete all local history?
history-purge-body = Saved copies of every file are removed from this computer. Your files themselves are not changed.
history-purge-confirm = Delete History
history-purged = Local history deleted.
settings-local-history = Keep local history of saved files
settings-local-history-detail = Keeps up to 50 versions per file for 30 days, on this computer only.
file-open-log = Open in Log Viewer…
log-lines = { $count ->
    [one] 1 line
   *[other] { $count } lines
    }
log-indexing = Reading… { $percent }%
log-matches = { $count ->
    [one] 1 matching line
   *[other] { $count } matching lines
    }
log-filter-hint = Filter lines
log-bad-pattern = Invalid pattern
log-follow = Follow
log-opened-large = { $name } is large, so it opened read-only in the log viewer.
tab-pin = Pin Tab
tab-unpin = Unpin Tab
edit-add-cursor-above = Add Cursor Above
edit-add-cursor-below = Add Cursor Below
edit-add-cursors-to-line-ends = Add Cursors to Line Ends
view-word-wrap = Word Wrap
view-check-spelling = Check Spelling
menu-go-to = Go To
edit-next-spelling-error = Next Spelling Error
edit-prev-spelling-error = Previous Spelling Error
spell-no-suggestions = No suggestions
spell-add = Add to Dictionary
spell-ignore = Ignore in This Document
spell-no-errors = No spelling errors.
spell-dictionary-add-failed = Could not add the word: { $error }. Saved words are unchanged. Check the personal dictionary file and try again.
# Shown when Next or Previous Spelling Error has searched for its time limit
# (in a very long document or line) without finding a misspelled word yet.
# { $shortcut } is that command's keyboard shortcut (for example F7 or ⌘;),
# { $command } its menu name when it has no shortcut. Pressing it again
# continues the search from where it stopped.
spell-search-paused = Still looking for spelling errors. Press { $shortcut } again to continue.
spell-search-paused-no-shortcut = Still looking for spelling errors. Choose { $command } again to continue.
spell-misspelled = Misspelled: { $word }. Suggestions: { $suggestions }.
spell-misspelled-no-suggestions = Misspelled: { $word }. No suggestions.
spell-needs-dictionary = Spell check needs a Hunspell dictionary. Install one for your language (for example hunspell-en-us).
spell-needs-windows-language = Spell check needs a Windows language with spelling. Add one in Settings › Time & language › Language & region.
spell-unavailable = Spell check is not available on this system yet.
settings-spelling-language = Spelling language
settings-spelling-match = Automatic (your languages)
view-minimap = Minimap
view-invisible-characters = Invisible Characters
status-invisibles-on = Invisible characters shown.
status-invisibles-off = Invisible characters hidden.
view-indent-guides = Indent Guides
status-indent-guides-on = Indent guides shown.
status-indent-guides-off = Indent guides hidden.
view-column-guide = Column Guide
status-wrap-on = Long lines now wrap to the window width.
status-wrap-off = Long lines no longer wrap.
settings-word-wrap = Wrap long lines
settings-minimap = Show minimap
settings-invisibles = Show invisible characters
settings-indent-guides = Show indent guides
settings-indent-guides-detail = In code, configuration and data files.
settings-color-swatches = Show color swatches
settings-column-guide = Show a column guide
settings-guide-column = Guide column
settings-suggest-words = Suggest words while typing in code
settings-suggest-words-detail = Shows matching words from your open tabs and the language’s keywords after three letters. In Markdown and plain text, use Complete Word in the Edit menu.
settings-close-pairs = Close brackets and quotes automatically
settings-close-pairs-detail = In code, configuration and data files. Also closes HTML and XML tags. With text selected, typing a bracket or quote goes around it.
settings-mark-word = Mark other places of the selected word
edit-go-to-line = Go to Line…
edit-go-to-heading = Go to Heading…
edit-go-to-matching-bracket = Go to Matching Bracket
edit-select-inside-brackets = Select Inside Brackets
bracket-no-match = No matching bracket found.
goto-line-hint = Line or line:column
goto-line-note = { $count ->
    [one] The document has 1 line.
   *[other] The document has { $count } lines.
    }
goto-line-invalid = Enter a line number, optionally followed by :column.
goto-heading-hint = Type to filter headings
goto-heading-none = This document has no headings.
edit-goto-anything = Go to Anything…
goto-anything-hint = File name, or :line, @symbol, #text
goto-anything-line = Go to line { $line }
goto-anything-open = Open
goto-anything-scanning = Listing files in { $folder }…
goto-anything-scanned = Files in { $folder }: { $count }
goto-anything-ignored = Ignored items not listed: { $count }
goto-anything-limit = Only the first { $max } files in { $folder } are listed.
folder-search-no-access = No access to { $folder }. Choose the folder to allow searching it.
folder-access-message = Choose { $folder } to give Text³ access to its files.
goto-anything-no-access = No access to { $folder }. Choose the folder to list its files.
folder-choose = Choose Folder…
goto-anything-symbols-none = No symbols in this document.
goto-anything-matches-none = No matches in this document.
format-xml = XML
format-yaml = YAML
tools-tree-error = Not valid { $format } at line { $line }, column { $column }: { $reason }
edit-select-next-occurrence = Select Next Occurrence
tools-record-macro = Start or Stop Macro Recording
tools-play-macro = Play Macro
macro-recording = Recording macro
macro-recorded = { $count ->
    [one] Macro recorded: 1 step.
   *[other] Macro recorded: { $count } steps.
    }
tools-compare-saved = Compare with Saved Version
tools-compare-clipboard = Compare with Clipboard
compare-saved-label = { $name } (on disk)
compare-clipboard-label = Clipboard
compare-saved-failed = Could not read the saved file: { $reason }
compare-clipboard-empty = The clipboard has no text to compare.
error-save-disk-full = { $name } was not saved: the disk is full. The file on disk is unchanged and your text is still here. Free some space, or use Save As to save it elsewhere.
error-save-permission = { $name } was not saved: you do not have permission to write it there. The file on disk is unchanged. Use Save As to save it elsewhere.
error-save-read-only-volume = { $name } was not saved: the disk is read-only. The file on disk is unchanged. Use Save As to save it elsewhere.
auto-save-refused = Not saved automatically: { $reason }
auto-save-changed = changed on disk
auto-save-read-only = read-only
auto-save-disk-full = disk full
auto-save-permission = no permission to write
auto-save-missing = no longer on disk
auto-save-encoding = a character is not in { $encoding }
disk-reloaded = { $name } changed on disk and was reloaded. Undo reverts it.
disk-changed = Changed on disk
disk-unreadable = Could not read from disk
disk-gone = No longer on disk
disk-keep = Keep My Version
replace-preview-title = { $count ->
    [one] Replace 1 match?
   *[other] Replace { $count } matches?
    }
replace-preview-confirm = { $count ->
    [one] Replace 1
   *[other] Replace { $count }
    }
replace-preview-more = Only the first 200 changed lines are shown.
replace-preview-stale = The document changed; nothing was replaced. Run Replace All again.
encoding-detected = Opened as { $encoding } (detected from the file’s contents).
encoding-suggested = Suggested from the file’s contents: { $encoding }. Check the preview before opening.
app-about = About Text³
menu-help = Help
app-help = Text³ Help
app-keyboard-shortcuts = Keyboard Shortcuts
app-report-problem = Report a Problem
about-version = Version { $version }
about-license = Free and open source under the Mozilla Public License 2.0.
about-ai = Developed with AI assistance (Claude by Anthropic) under the direction of its maintainer.
about-notices = Third-party components and their licenses are listed in THIRD_PARTY_NOTICES, included with every release.
about-source = Source code and issues on GitHub
about-privacy = Privacy policy
about-sponsor = Sponsor Text³ on GitHub
about-support = Text³ is free, works offline and has no ads or tracking. Sponsoring is how its development is funded.
about-support-store = Text³ is free and works offline, with no ads or tracking.
about-star = Star Text³ on GitHub
support-title = Support Text³
support-sponsor = Sponsor on GitHub
support-star = Star on GitHub
support-thanks = Thank you for using Text³.
support-done = Done
support-dont-show = Don’t show this again
settings-support-note = Show the support note after updates
support-link-hint = Opens github.com in your browser
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Support Text³…
support-once = A support purchase is a one-time payment. It is optional and unlocks nothing.
support-buy = Support with { $price }
support-loading = Getting prices from the store.
support-unreachable = Could not reach the store.
support-retry = Try again
support-disabled = Purchases are turned off on this device.
support-working = Waiting for the store.
support-pending = Waiting for approval.
support-failed = The purchase did not go through.
support-bought = Thank you for your support.
tools-xml-validate = Validate XML
tools-yaml-validate = Validate YAML
tools-markup-valid = Valid { $format }.
file-open-recent = Open Recent…
file-save-all = Save All
file-revert = Revert to Saved
recent-hint = Type to filter recent files
recent-none = No recent files yet.
revert-title = Discard changes to { $name }?
revert-body = The file is reloaded from disk. Undo brings your changes back.
revert-confirm = Discard and Reload
revert-done = Reloaded { $name } from disk.
status-saved-all = { $count ->
    [0] Nothing to save.
    [one] Saved 1 file.
   *[other] Saved { $count } files.
    }
edit-toggle-comment = Toggle Line Comment
edit-complete-word = Complete Word
menu-bookmarks = Bookmarks
edit-toggle-bookmark = Toggle Bookmark
edit-next-bookmark = Next Bookmark
edit-prev-bookmark = Previous Bookmark
edit-go-to-bookmark = Go to Bookmark…
edit-clear-bookmarks = Clear Bookmarks
bookmark-added = Bookmark added on line { $line }.
bookmark-removed = Bookmark removed from line { $line }.
bookmark-wrapped-first = Wrapped to the first bookmark.
bookmark-wrapped-last = Wrapped to the last bookmark.
bookmark-none = This document has no bookmarks.
bookmark-cleared = Bookmarks cleared.
bookmark-hint = Type to filter bookmarks
bookmark-line = Ln { $line }
menu-markdown = Markdown
edit-md-bold = Bold
edit-md-italic = Italic
edit-md-code = Inline Code
edit-md-link = Link
edit-md-heading = Heading
edit-md-bullet = Bulleted List
edit-md-numbered = Numbered List
edit-md-task = Task List
edit-md-quote = Quote
md-heading-level = Heading level { $level }.
md-heading-removed = Heading removed.
edit-indent = Indent Lines
edit-outdent = Outdent Lines
comment-unsupported = This file type has no line comments.
completion-list = Suggestions
completion-count = { $count ->
    [one] One suggestion
   *[other] { $count } suggestions
    }
completion-none = No suggestions
tab-close-others = Close Other Tabs
tab-close-all = Close All Tabs
file-copy-path = Copy File Path
file-reveal-macos = Show in Finder
file-reveal-windows = Show in Explorer
file-reveal-other = Show in File Manager
status-path-copied = File path copied.
tabs-kept-unsaved = { $count ->
    [one] 1 tab with unsaved changes was kept open.
   *[other] { $count } tabs with unsaved changes were kept open.
    }
status-indent-tabs = Tabs
status-indent-spaces = Spaces: { $count }
find-searching = Searching…
compare-ignore-whitespace = Ignore whitespace
tools-compare-file = Compare with File…
compare-file-failed = Could not compare with { $name }: { $reason }
cli-help =
    Usage:
      text3 [FILE…]               open files
      text3 FILE:12:5             open a file at a line and column
      text3 --wait FILE           wait until the files are closed
      text3 -                     open what another program prints
      text3 --diff LEFT RIGHT     compare two files side by side
      text3 --version             show the version
      text3 --help                show this help
    Use -- before file names that start with a dash.
input-too-large = The input is larger than { $size } MB and was not opened.
input-unreadable = The input could not be read as UTF-8 or UTF-16 text.
cli-unknown-option = Unknown option { $option }.
cli-diff-needs-two = --diff needs two files: text3 --diff LEFT RIGHT
window-move-tab-left = Move Tab Left
window-move-tab-right = Move Tab Right
edit-skip-occurrence = Skip to Next Occurrence
edit-select-all-occurrences = Select All Occurrences
too-many-cursors = More than 10,000 cursors would be needed. Nothing was selected.
no-word-at-cursor = No word at the cursor.
edit-insert-at-cursors = Insert Text or Numbers…
insert-at-cursors-hint = Text, or numbers like 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Type text, or a start number with an optional +step or -step. Start with an apostrophe to insert a number as text.
insert-at-cursors-numbers = Inserts { $values } at { $count ->
        [one] 1 cursor
       *[other] { $count } cursors
    }
insert-at-cursors-text = Inserts “{ $text }” at { $count ->
        [one] 1 cursor
       *[other] { $count } cursors
    }
insert-at-cursors-below-zero = The sequence goes below 0 at cursor { $n }. Use a smaller step.
insert-at-cursors-too-large = The sequence is too large at cursor { $n }. Use a smaller start or step.
insert-at-cursors-nothing = Nothing was inserted.
tools-play-macro-times = Play Macro Multiple Times…
macro-times-hint = Number of times
macro-times-note = From 1 to { $max }
macro-times-invalid = Enter a number from 1 to { $max }.
view-outline = Outline
view-distraction-free = Distraction-Free Mode
focus-mode-on = Distraction-free mode. Press Esc to leave.
focus-mode-off = Distraction-free mode off
view-log-follow = Follow Log
view-compare-ignore-whitespace = Ignore Whitespace in Comparison
outline-empty = No headings in this document.
outline-close = Close outline
folder-replace-placeholder = Replace with
folder-replace-name = Replace in folder with
folder-replace-run = Replace in Files…
replace-files-title = { $count ->
    [one] Replace 1 match in { $files ->
        [one] 1 file
       *[other] { $files } files
    }?
   *[other] Replace { $count } matches in { $files ->
        [one] 1 file
       *[other] { $files } files
    }?
}
replace-files-body = Files open in a tab are changed there and can be undone; save them yourself. Other files are saved now, and their previous contents are kept in local history when it is turned on. A file that changed on disk in the meantime is skipped.
replace-files-confirm = { $files ->
    [one] Replace in { $files } file
   *[other] Replace in { $files } files
}
replace-files-no-history = Local history is off, so files saved now cannot be restored.
replace-files-done = { $count ->
    [one] Replaced 1 match
   *[other] Replaced { $count } matches
} in { $files ->
    [one] 1 file
   *[other] { $files } files
} ({ $open } open in tabs, not saved).
replace-files-failed = { $failed ->
    [one] 1 file was not changed:
   *[other] { $failed } files were not changed; first:
} { $first }
image-outside = This image is outside the document’s folder.
image-allow = Show images from this folder
cli-help-integration =
    Integration with the file manager (current user only):
      text3 --register            add Text³ to “Open With” (Linux, Windows)
      text3 --unregister          remove it again
      text3 --default-apps[=plain,markdown,code,data,web]
                                  make Text³ the default app for these files
cli-registered = Text³ was added to “Open With”. { $place }
cli-unregistered = Text³ was removed from “Open With”.
cli-register-failed = The file manager integration could not be changed: { $reason }
cli-register-macos = On macOS nothing needs to be registered: once Text³.app is in the Applications folder, Finder offers it in Open With.
cli-register-store-windows = The Microsoft Store version needs no registration: Windows offers Text³ in Open with, and you choose default apps in Settings › Apps › Default apps.
cli-default-apps-set = Text³ now opens these file types: { $types }
cli-default-apps-unknown = Unknown file type group: { $group }. Known groups: plain, markdown, code, data, web.
setup-title = Set Up Text³
default-apps-title = Open files with Text³
default-apps-body = Text³ can be the app that opens these files when you double-click them. You can change this later in Settings › General.
default-apps-body-windows = On Windows you choose the default apps yourself: Text³ opens Settings › Default apps, where you pick Text³ for each file type.
default-apps-unavailable = This copy of Text³ cannot change the default apps: it is a portable copy, or on macOS it was not started from Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ cannot change the default apps: the xdg-mime program is missing. Install the xdg-utils package, then open this window again.
default-apps-stopped = The background task stopped.
default-apps-plain = Plain text and logs
default-apps-markdown = Markdown
default-apps-code = Source code and scripts
default-apps-data = Data and configuration
default-apps-web = Web pages and styles
default-apps-is-default = already Text³
default-apps-apply = Make Text³ the default
default-apps-open-settings = Open Windows Settings
default-apps-not-now = Not now
default-apps-close = Close
window-close = Close
default-apps-done = Text³ now opens the chosen file types.
default-apps-settings-opened = Windows Settings is open: choose Text³ for the file types it should open.
default-apps-failed = The default apps could not be changed: { $reason }
settings-default-apps = Default apps
settings-default-apps-button = Choose file types…
settings-tab-general = General
settings-tab-editor = Editor
settings-tab-appearance = Appearance
settings-shortcut-search = Search commands or keys
settings-font = Font
settings-font-default = Built-in monospace
settings-font-filter = Filter fonts
settings-font-none = No matching fonts
settings-font-count = { $count ->
    [one] 1 font
   *[other] { $count } fonts
    }
settings-font-loading = Looking for installed fonts…
settings-font-missing = The font { $font } was not found; using the built-in font.
language-auto = Detect automatically
language-choose = Choose the syntax language of this tab
tools-xml-format = Format XML
tools-save-macro = Save Macro…
tools-play-saved-macro = Play Saved Macro…
tools-delete-saved-macro = Delete Saved Macro…
macro-save-hint = Macro name
macro-save-note = A saved macro with the same name is replaced.
macro-save-empty = Nothing to save: record a macro first.
macro-saved = Macro saved: { $name }
macro-deleted = Macro deleted: { $name }
macro-name-invalid = Enter a name of 1 to { $max } characters on one line.
macro-save-too-large = This macro is too long to save.
macro-save-full = Up to { $max } macros can be saved. Delete one first.
macro-save-failed = Could not save the macros: { $error }
macro-saved-hint = Type to filter saved macros
macro-saved-none = No saved macros yet.
settings-shortcut-import-npp = Import from Notepad++…
settings-shortcut-import-npp-hint = Choose a Notepad++ shortcuts.xml. On Windows it is in %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Imported from Notepad++: { $imported }. Skipped: { $skipped }. Conflicts left: { $conflicts }.
settings-shortcut-import-npp-failed = Could not import { $name }: { $reason }
settings-shortcut-import-npp-too-large = The file is larger than 1 MiB.
settings-shortcut-import-npp-invalid = The file is not a valid Notepad++ shortcuts.xml.
view-split-right = Split Right
view-split-down = Split Down
view-close-pane = Close Pane
view-focus-next-pane = Focus Next Pane
view-focus-prev-pane = Focus Previous Pane
view-focus-next-region = Focus Next Region
view-focus-prev-region = Focus Previous Region
status-pane-limit = Pane limit reached (at most { $max }).
a11y-csv-grid = CSV table
a11y-log-lines = Log lines
a11y-grid-cell = Row { $row }, column { $column }: { $name }
a11y-grid-cell-plain = Row { $row }, column { $column }
a11y-grid-column-header = Column { $column } header
a11y-grid-row-header = Row { $row }
a11y-edit-field = Editing { $item }
a11y-json-tree = JSON tree
a11y-xml-tree = XML tree
a11y-yaml-tree = YAML tree
a11y-tree-item = Level { $level }
a11y-tree-item-expanded = Level { $level }, expanded
a11y-tree-item-collapsed = Level { $level }, collapsed
a11y-tree-object = Object, entries: { $count }
a11y-tree-list = List, items: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Attribute { $name }
a11y-tree-text = Text
a11y-pane = Pane { $pane } of { $count }: { $name }
a11y-pane-active = Pane { $pane } of { $count }: { $name }, active
a11y-pane-editor = Text editor, pane { $pane } of { $count }: { $name }
a11y-mermaid-flowchart = Flowchart. Nodes: { $nodes }, links: { $links }.
a11y-mermaid-sequence = Sequence diagram. Participants: { $participants }, messages: { $messages }.
a11y-mermaid-state = State diagram. States: { $states }, transitions: { $transitions }.
a11y-mermaid-class = Class diagram. Classes: { $classes }, relationships: { $relations }.
a11y-mermaid-er = Entity relationship diagram. Entities: { $entities }, relationships: { $relations }.
a11y-mermaid-gantt = Gantt chart, { $title }. Sections: { $sections }, tasks: { $tasks }, from { $start } to { $end }.
a11y-mermaid-gantt-untitled = Gantt chart. Sections: { $sections }, tasks: { $tasks }, from { $start } to { $end }.
preview-mermaid-gantt-excludes = Excluded days are ignored; durations count calendar days.
a11y-mermaid-pie = Pie chart, { $title }. { $list }.
a11y-mermaid-pie-untitled = Pie chart. { $list }.
a11y-mermaid-journey = User journey, { $title }. Sections: { $sections }, tasks: { $tasks }.
a11y-mermaid-journey-untitled = User journey. Sections: { $sections }, tasks: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Timeline, { $title }. Periods: { $periods }, events: { $events }.
a11y-mermaid-timeline-untitled = Timeline. Periods: { $periods }, events: { $events }.
a11y-mermaid-mindmap = Mind map, { $root }. Ideas: { $ideas }.
a11y-mermaid-quadrant = Quadrant chart, { $title }. Points: { $list }.
a11y-mermaid-quadrant-untitled = Quadrant chart. Points: { $list }.
preview-mermaid-pie-ignored = Slices with zero or negative values are not shown.
a11y-task-empty = Empty task
a11y-shortcut-change = Change shortcut for { $command }
a11y-shortcut-change-current = Change shortcut for { $command }, now { $keys }
a11y-shortcut-reset = Reset shortcut for { $command }
status-line-ending-choose = Change the line endings of this file
status-encoding-choose = Reopen or save with another encoding
status-indent-choose = Change the indentation of this file
status-position-choose = Go to line
a11y-settings-sections = Settings sections
a11y-tab-strip = Open files
a11y-tab-unsaved = { $name }, unsaved changes
a11y-tab-log = { $name }, log viewer, read-only
a11y-tab-compare = { $left } compared with { $right }
migration-copied = Settings and data from an earlier version were copied to Text³. The old folders were left unchanged.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "," }000
count-status = Characters: { $chars } · Words: { $words }
count-status-selection = Characters: { $chars } of { $total-chars } · Words: { $words } of { $total-words }
count-choose = Character, word, line and byte counts
count-a11y-pending = Characters and words: not counted yet. Open for the counts.
count-heading-selection = Selection
count-heading-document = Document
count-characters = Characters
count-characters-no-spaces = Characters (no spaces)
count-words = Words
count-lines = Lines
count-bytes = Bytes ({ $encoding })
count-unencodable = Some characters cannot be saved as { $encoding }.
count-counting = Counting…
settings-show-counts = Show the character and word count in the status bar
view-folder-sidebar = Folder Sidebar
file-open-folder = Open Folder…
view-reveal-in-sidebar = Reveal Active File in Sidebar
sidebar-refresh = Refresh
sidebar-close = Close folder sidebar
sidebar-name = Folder sidebar: { $folder }
sidebar-name-empty = Folder sidebar
sidebar-empty-title = No folder open
sidebar-empty-body = Open a folder to see its files here.
sidebar-loading = Loading…
sidebar-more = { $count ->
    [one] … and 1 more
   *[other] … and { $count } more
    }
sidebar-failed = This folder could not be read: { $reason }
sidebar-open = Open
sidebar-open-other-pane = Open in Other Pane
sidebar-new-file = New File
sidebar-new-folder = New Folder
sidebar-rename = Rename
sidebar-trash = Move to Trash
sidebar-name-field = Name
sidebar-trashed = Moved { $name } to the { $bin }
sidebar-bin-macos = Trash
sidebar-bin-windows = Recycle Bin
sidebar-bin-other = Trash
sidebar-trash-title = Move { $name } to the { $bin }?
sidebar-trash-body = Items inside: { $count }. You can restore it from the { $bin }.
sidebar-err-exists = { $name } already exists here.
sidebar-err-invalid = A name cannot be empty or contain \ : * ? { "\"" } < > |.
sidebar-err-outside = That is outside the open folder.
sidebar-err-rename = Could not rename { $name }: { $reason }. Nothing was changed.
sidebar-err-create = Could not create { $name }: { $reason }. Nothing was changed.
sidebar-err-trash = { $name } could not be moved to the { $bin }: { $reason }. It was not deleted.
sidebar-renamed = Renamed: { $name }
sidebar-created = Created: { $name }
file-rename = Rename File
goto-anything-no-folder = Save the file or open a folder to list its files.

# User-defined syntax languages (#467). “Language” in the language-open-folder,
# language-folder-failed, language-loaded and language-error-… messages means a
# programming or markup language (syntax highlighting), not the interface
# language or a spelling language.
language-open-folder = Open Languages Folder
language-folder-failed = The languages folder could not be opened: { $reason }
language-loaded = Language “{ $name }” loaded.
language-error-line = { $file }, line { $line }: { $reason }
language-error-format = expected key = value
language-error-key = unknown key “{ $key }”
language-error-value = “{ $key }” has a value that is not allowed
language-error-limit = “{ $key }” has more than { $max } entries
language-error-name = { $file }: the name is missing or already used by another language
language-error-size = { $file } is larger than { $max } KB
language-error-read = { $file } could not be read: { $reason }
language-error-encoding = { $file } is not UTF-8 text
language-error-too-many = { $file } was not read: only the first { $max } language files are read
language-error-skipped = { $error }. This file was not loaded; other languages still work. Fix it and save again.

language-pick-hint = Type to filter syntax languages

# Errors in the user’s .theme files, shown under Open Themes Folder in
# Settings › Appearance. { $key } is a word copied from the file (for example
# accent) and #RRGGBB is the color format: keep both exactly as they are.
theme-error-line = { $file }, line { $line }: { $reason }
theme-error-format = expected key = value
theme-error-key = unknown key “{ $key }”
theme-error-color = “{ $key }” is not a #RRGGBB color
theme-error-style = “{ $key }” can only be followed by bold, italic or underline after its color
theme-error-name = { $file }: the name is missing
theme-error-size = { $file } is larger than { $max } KB
theme-error-encoding = { $file } is not UTF-8 text
theme-error-read = { $file } could not be read: { $reason }
theme-error-too-many = { $file } was not read: only the first { $max } theme files are read
theme-error-kept = { $error }. The theme keeps its current look; fix the file and save again.
theme-file-missing = The theme file is missing or empty. The theme keeps its current look; restore the file and save it.
theme-contrast-low = Low contrast: “{ $key }” on “{ $background }” is { $ratio }:1. At least { $needed }:1 is recommended.

# Printing (#468).
# File menu item and command palette entry. Opens the system print dialog, so it ends in “…”.
file-print = Print…
# File menu item and command palette entry. Opens a save dialog that writes the document as a PDF file, so it ends in “…”.
file-export-pdf = Export as PDF…
# Check box in the print dialog: print a line number before each line.
print-line-numbers = Line numbers
# Check box in the print dialog: print code in the colors of the syntax highlighting (always on white paper). Off prints black text.
print-syntax-colors = Syntax colors
# Check box in the print dialog: print the file name and date at the top of each page and the page number at the bottom.
print-header-footer = Header and footer
# Windows print dialog: name of the choice between printing all the text and only the selected text (shown only when there is a selection). Sentence case, no colon.
print-range = Text to print
# Windows print dialog: item of “Text to print” that prints the whole document.
print-range-all = All text
# Windows print dialog: item of “Text to print” that prints only the selected text; its lines keep their line numbers.
print-range-selection = Selection
# Print and Export as PDF dialogs, Markdown files only: label shown before the choice between
# printing the Markdown source text and the formatted preview (#532), with the colon your language
# puts after a label (for example "Markdown :" in French, "Markdown：" in Chinese and Japanese).
print-markdown-label = Markdown:
# The same choice's name for screen readers, without the colon. "Markdown" is the file format's name.
print-markdown = Markdown
# The two items of that choice. Same words as View › Markdown Source / Markdown Preview.
print-markdown-source = Source
print-markdown-preview = Preview
# Footer on each printed page, e.g. “Page 2 of 5”.
print-page-of = Page { $page } of { $pages }
# Status bar while a long document is split into pages. $name is a file name.
print-preparing = Preparing { $name } for printing
# Status bar error when printing could not start. $name is a file name. Says what is kept.
print-failed = { $name } was not printed. Your text is unchanged.
# Status bar after Quit while a printed job is still being sent to the printer. $name is a file name. Quit again quits at once (unsaved text is kept as on any quit).
print-quit-waiting = Text³ quits when { $name } has gone to the printer. Quit again to quit now.
# Status bar after Quit while an Export as PDF is still being written. $pdf is the PDF's file name. Quit again quits at once and the PDF is not saved.
print-quit-waiting-export = Text³ quits when { $pdf } has been saved. Quit again to quit now without it.
# Title of the save dialog opened by Export as PDF… (Title Case, no “…”).
pdf-export-title = Export as PDF
# Default button of that save dialog. A verb.
pdf-export-button = Export
# Check box in the Export as PDF dialog, shown when text is selected: export only the selected lines (they keep their line numbers).
pdf-export-selection = Selection only
# Status bar on Windows while a PDF is being written (no “…”, G1). $pdf is the PDF's file name. Esc is the key that stops it; keep the key's name as it is.
pdf-exporting = Exporting { $pdf }. Press Esc to stop.
# Status bar after Export as PDF. $pdf is the new PDF's file name only.
pdf-exported = Exported { $pdf }
# Status bar error. $pdf is a file name, $reason one of the pdf-reason-… messages below. Says what is kept and what to do next.
pdf-export-failed = { $pdf } was not saved: { $reason }. Your text is unchanged. Choose another place and try again.
# Status bar: Export as PDF's save dialog was answered after the tab it was opened for had been closed. $pdf is the chosen file name.
pdf-export-tab-closed = { $pdf } was not exported: its tab was closed.
# Reason in pdf-export-failed, lowercase, no full stop: the folder cannot be written to.
pdf-reason-denied = you may not save in that folder
# Reason in pdf-export-failed, lowercase, no full stop.
pdf-reason-full = the disk is full
# Reason in pdf-export-failed, lowercase, no full stop: Windows writes PDFs through its built-in “Microsoft Print to PDF” printer, an optional Windows feature. Keep the printer's name in English, as Windows shows it.
pdf-reason-no-printer = the “Microsoft Print to PDF” printer is turned off in Windows Features or not installed
# Reason in pdf-export-failed, lowercase, no full stop: the Windows PDF printer reported an error, went offline or needs attention; the job was removed. Keep the printer's name in English.
pdf-reason-printer = the “Microsoft Print to PDF” printer reported a problem with the job
# Reason in pdf-export-failed, lowercase, no full stop.
pdf-reason-other = the system could not write the PDF
# Reason in pdf-export-failed, lowercase, no full stop: the chosen PDF name is a document open in a tab.
pdf-reason-open = that file is open in Text³
# Status bar error on Windows: another program holds the PDF, so the new one was saved beside it. $pdf and $kept are file names.
pdf-export-in-use = { $pdf } is in use by another app, so it was not replaced. The new PDF is { $kept }.
# Status bar error: a file with the chosen PDF name appeared while the PDF was being written, so the new one was saved beside it. $pdf and $kept are file names.
pdf-export-appeared = A file named { $pdf } appeared during the export, so it was not replaced. The new PDF is { $kept }.
# Status bar, shown once to people who upgraded, the first time they press the Print shortcut.
# $shortcut is Go to Anything’s new shortcut as the app writes it (for example ⌘T); keep it as is.
goto-anything-moved = This shortcut now prints. Go to Anything is { $shortcut }.
# macOS shows this under “Allow Text³ to find devices on local networks?” the first time the print dialog opens. Keep Text³ as it is.
macos-local-network-usage = Lets the print dialog find printers on your local network. Text³ uses this for nothing else.

# Toolbar (#548): one row of command buttons above the tabs, hidden by
# default, and its list in Settings › Toolbar.
# View › Show menu check item that shows or hides the toolbar row above the tabs.
view-toolbar = Toolbar
# View menu submenu holding the window parts that can be shown or hidden: Toolbar, Folder Sidebar, Outline, Minimap, and what is marked in the text. Must differ from the View menu's own name.
menu-show = Show
# Settings section name.
settings-tab-toolbar = Toolbar
# Settings › Toolbar check box.
settings-toolbar-show = Show the toolbar
# Heading above (and accessible name of) the list of commands shown on the toolbar, in order.
settings-toolbar-items = Toolbar items
# Button acting on the selected list item.
settings-toolbar-move-up = Move Up
# Button acting on the selected list item.
settings-toolbar-move-down = Move Down
# Button acting on the selected list item.
settings-toolbar-remove = Remove
# Opens the command palette to pick a command; ends in “…” because a choice follows.
settings-toolbar-add-command = Add Command…
# Adds a thin divider line after the selected item.
settings-toolbar-add-separator = Add Separator
# Puts the default toolbar items back.
settings-toolbar-reset = Reset to Default
# Shown under the list.
settings-toolbar-hint = Commands are added after the selected item. Drag items to reorder them.
# A list item standing for the thin divider line between toolbar buttons.
settings-toolbar-separator = Separator
# Shown in the list when it has no items.
settings-toolbar-empty = The toolbar has no items. Add a command, or reset to the default.
# Read out by screen readers after moving an item. $command is a command name, e.g. “Undo”; $position and $count are numbers.
settings-toolbar-moved = { $command }, position { $position } of { $count }
# Context menu of the toolbar: opens Settings › Toolbar.
toolbar-customize = Customize Toolbar…
# Context menu of the toolbar.
toolbar-hide = Hide Toolbar
# Context menu of a toolbar button.
toolbar-remove-item = Remove from Toolbar
# Accessible name and tooltip of the ⋯ button holding the commands that do not fit.
toolbar-more = More toolbar commands
# Accessible name of the toolbar row.
a11y-toolbar = Toolbar
# Placeholder text of the command palette when adding a command to the toolbar.
palette-add-to-toolbar = Choose a command to add to the toolbar
# Shown beside a command in that palette when it is already on the toolbar.
palette-on-toolbar = On the toolbar

# Toolbar appearance (#780)
toolbar-display = Show
toolbar-icons-only = Icons only
toolbar-icons-text = Icons and text
toolbar-text-only = Text only
toolbar-icon-size = Icon size
toolbar-icon-small = Small
toolbar-icon-large = Large
toolbar-change-icon = Change Icon…
toolbar-reset-icon = Reset Icon

# Change marks against the committed version (#466)
tools-compare-committed = Compare with Committed Version
compare-committed-label = Committed version
edit-next-change = Next Change
edit-prev-change = Previous Change
edit-stage-change = Stage Change
edit-discard-change = Discard Change
change-staged = Staged change { $index } of { $total }.
change-staged-unsaved = Staged change { $index } of { $total } from the text in the editor (not saved yet).
change-discarded = Discarded change { $index } of { $total }.
change-already-staged = Change { $index } is already staged.
change-none-here = There is no change at the caret.
change-err-no-git = Git was not found. Nothing was changed.
change-err-locked = Git is busy with another operation (index.lock). Try again in a moment.
change-err-conflict = This file has merge conflicts. Resolve them first.
change-err-failed = Could not stage the change: { $reason }. Your text is unchanged.
change-err-encoding = Only UTF-8 files can be staged. Nothing was changed.
settings-change-marks = Mark changed lines in the gutter
change-added = Change { $index } of { $total }, { $count ->
    [1] line { $first }
   *[other] lines { $first } to { $last }
    }, added
change-changed = Change { $index } of { $total }, { $count ->
    [1] line { $first }
   *[other] lines { $first } to { $last }
    }, changed
change-deleted = Change { $index } of { $total }, deleted before line { $line }
change-deleted-end = Change { $index } of { $total }, deleted at the end
change-none = No changes since the last commit.
change-not-committed = This file has no committed version.
change-too-large = File too large for change marks.
compare-committed-unavailable = Could not start reading the committed version.
change-tip-added = Added line
change-tip-changed = Changed line
change-tip-deleted = Deleted lines above
settings-keymode = Key mode
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Vim Key Mode
vim-mode-normal = NORMAL
vim-mode-insert = INSERT
vim-mode-visual = VISUAL
vim-mode-visual-line = VISUAL LINE
vim-announce-normal = Normal mode
vim-announce-insert = Insert mode
vim-announce-visual = Visual mode
vim-announce-visual-line = Visual line mode
vim-too-large = That count would produce too much text. Nothing was changed.
vim-label-search = Search
vim-label-search-back = Search backward
vim-label-command = Command line
vim-not-found = Pattern not found: { $pattern }
vim-no-search = No previous search
vim-not-a-command = Not a Text³ command: { $text }
vim-press-esc = Nothing was changed. Press Esc to continue.
vim-macro-not-kept = Macro { $name } was not recorded: the mouse, menus and searches cannot be played back.
vim-macro-none-yet = There is no macro to repeat.
vim-macro-missing = There is no macro { $name }.
vim-macro-ended = The macro was stopped: it ran too long or made too much text. Undo takes back all of it.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Open Extensions Folder
extensions-folder-failed = The extensions folder could not be opened: { $reason }
menu-extensions = Extensions
extensions-install-folder = Install Extension from Folder…
extensions-install-file = Install Extension from File…
extensions-file-filter = Extension archive
extensions-manage = Manage Extensions…
extensions-use = Use extensions
extensions-none = No extensions installed.
extension-not-loaded = Not loaded: { $reason }
extension-remove = Remove…
extension-remove-name = Remove “{ $name }”…
extension-install-title = Install “{ $name }”?
extension-replace-title = Replace “{ $name }”?
extension-install-version = Version { $version }
extension-install-author = Author: { $author }
extension-install-description = Description: { $description }
extension-install-contents = Languages: { $languages }, themes: { $themes }, recipes: { $recipes }
extension-install-data-only = It contains only data. No code is run.
extension-install-commands = Commands: { $names }
extension-command-name = “{ $name }”
extension-code-unavailable = This version of Text³ does not run extension code, so its commands are not available.
extension-install-hash = SHA-256
extension-replace-installed = Installed: version { $version }
extension-replace-new = New: version { $version }
extension-replace-note = The installed files are removed.
extension-replace-unreadable = The installed version cannot be read.
extension-install-confirm = Install
extension-replace-confirm = Replace
extension-installed = Extension installed: { $name }
extension-preparing = Checking the extension…
extension-same = This extension is already installed.
extension-install-failed = Not installed: { $reason }. Nothing was changed.
extension-error-archive = the archive is damaged or cannot be read
extension-error-entry = “{ $file }” has a path that is not allowed
extension-error-duplicate = “{ $file }” appears twice
extension-error-archive-size = the archive unpacks to too much data
extension-error-write = the files could not be written
extension-error-changed = the installed extension changed after the dialog was shown
extension-error-read = the files could not be read
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml is missing or invalid
extension-error-id = the folder name may only use a-z, 0-9 and “-”, at most 32 characters
extension-error-file-id = the file name may only use a-z, 0-9 and “-”, at most 32 characters
extension-error-limit = more than { $max } { $what }
extension-what-packages = packages
extension-what-files = files
extension-error-link = “{ $file }” is a link; links are not followed
extension-error-recipe = { $file } is not UTF-8 text of at most { $max } KB
extension-error-module = { $file } is missing or larger than { $max } MB
extension-error-wasm = { $file } is not a WebAssembly module
extension-error-api = package.toml asks for an “api” that this version of Text³ does not have
extension-error-commands = commands need “api = 1”, keys “command.1” to “command.16” with a name of 1 to 40 characters each, without quotation marks, and the file { $file }
extension-error-clash = “{ $name }” is already used; this one was not loaded
extension-error-claimed = “{ $name }” uses file types that a built-in language already handles; this one was not loaded
extension-error-more = and { $count } more problems
tools-run-extension-command = Run Extension Command…
extension-command-entry = Extension “{ $package }”: { $command }
extension-command-hint = Choose an extension command
extension-command-none = No extension commands. Install an extension that has them.
extension-command-done = { $name } finished.
extension-command-failed = { $name } did not run: { $reason }. Your text was not changed.
extension-command-message = { $name } made no change. Its message: { $message }
extension-command-stale = The tab or the text changed while { $name } ran. Your text was not changed.
extension-command-dialog = A dialog was open when { $name } finished. Your text was not changed.
extension-reason-limit = it needs more time or memory than an extension may use
extension-reason-input = the text is larger than { $max } MB
extension-reason-result = its result is too large
extension-reason-code = its code could not be run
extension-reason-changed = its files changed; choose it again
extension-reason-encoding = this file is not UTF-8
extension-reason-cancelled = it was cancelled
extension-reason-gone = the extension was turned off or removed
extension-turned-off = Extension “{ $name }” was turned off after reaching a limit three times. You can turn it on in Settings › Extensions.
extension-install-code = It contains code: { $count ->
        [one] 1 text command
       *[other] { $count } text commands
    }. The code gets only the text you run it on and a few facts about it (language, line ending, tab width). It has no access to your files or the network.
extension-what-recipe-mb = MB of recipe files

settings-icons = Icons
settings-icons-default = Text³ (default)
icon-pack-error-size = Icon pack “{ $name }” is larger than { $max } KB; the built-in icons are used
icon-pack-error-encoding = Icon pack “{ $name }” is not UTF-8 text; the built-in icons are used
icon-pack-error-read = Icon pack “{ $name }” could not be read: { $reason }
icon-pack-skipped = Icon pack “{ $name }”: { $count } not used, the built-in icons are drawn instead. First problem on line { $line }: { $reason }
icon-pack-why-syntax = not understood
icon-pack-why-range = a number is outside -2 to 18 (circle radius 0.1 to 10)
icon-pack-why-size = too many segments or points
icon-pack-why-duplicate = the icon is defined twice
icon-pack-why-many = only the first 200 icons are read

# Recipes (#956)
menu-recipes = Recipes
tools-run-recipe = Run Recipe…
tools-open-recipes-folder = Open Recipes Folder
recipe-palette-entry = Recipe: { $name }
recipe-pick-hint = Choose a recipe to run
recipe-pick-none = No recipes yet. Put .t3recipe.json files in the recipes folder (Tools › Recipes › Open Recipes Folder).
recipe-error-step-failed = Step { $n } ({ $action }) could not run: { $reason }. Your text was not changed.
recipe-error-unknown-step = This recipe uses an action Text³ does not have ({ $id }). It was not run.
recipe-error-invalid = This recipe file is not valid. Your text was not changed.
recipe-cancelled = Recipe cancelled. Your text was not changed.
recipe-done = Recipe finished, { $count ->
    [one] { $count } step
   *[other] { $count } steps
}. Undo reverts it.
recipe-stale = The text changed while the recipe ran. Your text was not changed.
recipe-reason-too-large = the result is larger than 64 MB
recipe-running = Running { $name }…
recipe-preview-title = Preview: { $name }
recipe-preview-confirm = Apply Recipe
recipe-folder-failed = The recipes folder could not be opened: { $reason }
recipe-loading = Looking for recipes…
recipe-error-crashed = The recipe stopped unexpectedly. Your text was not changed.
recipe-example-tidy-lines = Tidy lines
recipe-example-unique-sorted = Unique sorted lines
recipe-example-base64-json = Decode Base64 to readable JSON
recipe-example-json-url = Minify JSON for a URL
recipe-example-spaces-lf = Spaces and LF
recipe-example-label = { $name } (example)
tools-copy-example-recipe = Copy Example Recipe…
recipe-copy-hint = Choose an example to copy
recipe-copied = Copied to your recipes: { $name }
recipe-copy-failed = The example could not be copied: { $reason }
tools-save-recipe = Save Last Actions as Recipe…
recipe-save-hint = Recipe name
recipe-save-note = Steps: { $steps }. A recipe of yours with the same name is replaced.
recipe-save-empty = Nothing to save. Use a Tools action such as Sort Lines first.
recipe-save-too-long = Up to { $max } actions can be saved. Nothing was saved.
recipe-save-full = Up to { $max } recipes can be saved. Delete one first.
recipe-saved = Recipe saved: { $name }
recipe-save-failed = The recipe could not be saved: { $reason }
tools-new-recipe = New Recipe…
tools-edit-recipe = Edit Recipe…
recipe-editor-title = Recipe Editor
recipe-edit-hint = Choose a recipe to edit
recipe-steps = Steps
recipe-add-step = Add Step…
recipe-no-steps = No steps yet. Add a step.
recipe-step-remove-empty = Remove Empty Lines
recipe-step-reverse = Reverse Lines
recipe-name-taken = A recipe with this name already exists.
settings-editor-example-recipes = Show example recipes
save-cut-title = Saving { $name } did not finish
save-cut-incomplete = The file may be incomplete.
save-cut-missing = The file is no longer on disk.
save-cut-unchecked = Text³ cannot read the file now, so it may be incomplete.
save-cut-kept = Text³ kept a copy of the text it had before that save, made { $date }.
save-cut-newer = Your newer unsaved text is also restored, in the tab for this file.
save-cut-stays = The copy stays until you delete it.
save-cut-bad-copy = Text³ cannot read the copy of the earlier text.
save-cut-open = Open Old Text
save-cut-later = Later
save-cut-delete = Delete Old Text
save-cut-tab = { $name } (old text)
save-cut-conflict-body = The last save of this file did not finish. Overwriting replaces what is in it now.
save-cut-delete-failed = Could not delete the old text: { $reason }
error-file-dialog-unavailable = No file dialog found. Install xdg-desktop-portal-gtk or zenity; your edits are still open.
