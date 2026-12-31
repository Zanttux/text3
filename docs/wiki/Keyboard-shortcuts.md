# Keyboard shortcuts

Every command is in a menu, and the menu shows its shortcut next to it.
You can also run any command by name from the command palette
(**View › Command Palette…**).

On macOS, Cmd is the Command key (⌘) and Option is the Option key (⌥).
Where a table says Ctrl on macOS, it means the Control key (⌃).

You can change any shortcut, or switch to the Notepad++ preset, in
**Settings › Keyboard shortcuts**: see [Change a shortcut](#change-a-shortcut)
below. For Vim keys, see [Vim mode](Vim-mode).

## Default shortcuts

### File

On macOS, Settings… and Quit Text³ are in the Text³ menu. On Linux,
File › Print… and Export as PDF… need GTK 3, which most desktops have;
without it they are not shown and Go to Anything stays on Ctrl+P (see
[[Print]]).

| Command | Windows and Linux | macOS |
|---|---|---|
| New Tab | `Ctrl+N` | `Cmd+N` |
| Open… | `Ctrl+O` | `Cmd+O` |
| Open Recent… | `Ctrl+Shift+E` | `Cmd+Shift+E` |
| Save | `Ctrl+S` | `Cmd+S` |
| Save As… | `Ctrl+Shift+S` | `Cmd+Shift+S` |
| Save All | `Ctrl+Alt+S` | `Cmd+Option+S` |
| Close Tab | `Ctrl+W` | `Cmd+W` |
| Reopen Closed Tab | `Ctrl+Shift+T` | `Cmd+Shift+T` |
| Print… | `Ctrl+P` | `Cmd+P` |
| Settings… | `Ctrl+,` | `Cmd+,` |
| Quit Text³ | `Ctrl+Q` | `Cmd+Q` |

### Edit

| Command | Windows and Linux | macOS |
|---|---|---|
| Undo | `Ctrl+Z` | `Cmd+Z` |
| Redo | `Ctrl+Shift+Z` | `Cmd+Shift+Z` |
| Cut | `Ctrl+X` | `Cmd+X` |
| Copy | `Ctrl+C` | `Cmd+C` |
| Paste | `Ctrl+V` | `Cmd+V` |
| Select All | `Ctrl+A` | `Cmd+A` |
| Find… | `Ctrl+F` | `Cmd+F` |
| Find Next | `Ctrl+G` | `Cmd+G` |
| Find Previous | `Ctrl+Shift+G` | `Cmd+Shift+G` |
| Replace… | `Ctrl+H` | `Cmd+Option+F` |
| Find in Folder… | `Ctrl+Shift+F` | `Cmd+Shift+F` |
| Go to Anything… | `Ctrl+T` | `Cmd+T` |
| Go to Line… | `Ctrl+L` | `Cmd+L` |
| Go to Heading… | `Ctrl+Shift+O` | `Cmd+Shift+O` |
| Go to Matching Bracket | `Ctrl+J` | `Cmd+J` |
| Select Inside Brackets | `Ctrl+Shift+J` | `Cmd+Shift+J` |
| Toggle Bookmark | `Ctrl+F2` | `Cmd+F2` |
| Next Bookmark | `F2` | `F2` |
| Previous Bookmark | `Shift+F2` | `Shift+F2` |
| Toggle Line Comment | `Ctrl+/` | `Cmd+/` |
| Complete Word | `Ctrl+Space` | `Ctrl+Space` |
| Bold | `Ctrl+B` | `Cmd+B` |
| Italic | `Ctrl+I` | `Cmd+I` |
| Inline Code | `Ctrl+E` | `Cmd+E` |
| Link | `Ctrl+K` | `Cmd+K` |
| Indent Lines | `Ctrl+]` | `Cmd+]` |
| Outdent Lines | `Ctrl+[` | `Cmd+[` |
| Duplicate Line | `Alt+Shift+Down` | `Option+Shift+Down` |
| Delete Line | `Ctrl+Shift+K` | `Cmd+Shift+K` |
| Move Line Up | `Alt+Up` | `Option+Up` |
| Move Line Down | `Alt+Down` | `Option+Down` |
| Add Cursor Above | `Ctrl+Alt+Up` | `Cmd+Option+Up` |
| Add Cursor Below | `Ctrl+Alt+Down` | `Cmd+Option+Down` |
| Select Next Occurrence | `Ctrl+D` | `Cmd+D` |
| Skip to Next Occurrence | `Ctrl+Shift+D` | `Cmd+Shift+D` |
| Select All Occurrences | `Ctrl+Shift+L` | `Cmd+Shift+L` |
| Next Spelling Error | `F7` | `Cmd+;` |
| Previous Spelling Error | `Shift+F7` | `Cmd+Shift+;` |

On a Mac, a shortcut whose character needs Option on your keyboard gets
another key from macOS, and the menus show it. On a Finnish keyboard, for
example, Indent Lines is `Cmd+Ä` and Outdent Lines is `Cmd+Ö`. Tab and
Shift+Tab indent and outdent selected lines on every keyboard.

Bold, Italic, Inline Code and Link work in Markdown files
(**Edit › Markdown**).

### View

| Command | Windows and Linux | macOS |
|---|---|---|
| Command Palette… | `Ctrl+Shift+P` | `Cmd+Shift+P` |
| Markdown Source and Preview | `Ctrl+Shift+V` | `Cmd+Shift+V` |
| Distraction-Free Mode | `F11` | `Cmd+Ctrl+Shift+F` |
| Folder Sidebar | `Ctrl+Shift+B` | `Cmd+Shift+B` |
| Split Right | `Ctrl+\` | `Cmd+\` |
| Focus Next Region | `F6` | `F6` |
| Focus Previous Region | `Shift+F6` | `Shift+F6` |
| Zoom In | `Ctrl+Plus` | `Cmd+Plus` |
| Zoom Out | `Ctrl+Minus` | `Cmd+Minus` |
| Actual Size | `Ctrl+0` | `Cmd+0` |

`Ctrl` (macOS: `Cmd`) with the mouse wheel zooms too, and on macOS so
does a pinch on the trackpad.

Focus Next Region moves the keyboard focus between the parts of the
window: the toolbar (when shown), the tab bar, the editor panes, open panels such as the find bar
or the folder sidebar, and the status bar.

### Tools

| Command | Windows and Linux | macOS |
|---|---|---|
| Record Macro | `Ctrl+Shift+R` | `Cmd+Shift+R` |
| Play Macro | `Ctrl+Shift+M` | `Cmd+Shift+M` |

The same shortcut starts and stops recording.

### Window

| Command | Windows and Linux | macOS |
|---|---|---|
| Next Tab | `Ctrl+Tab` | `Ctrl+Tab` |
| Previous Tab | `Ctrl+Shift+Tab` | `Ctrl+Shift+Tab` |
| Move Tab Left | `Ctrl+Shift+Page Up` | `Ctrl+Shift+Page Up` |
| Move Tab Right | `Ctrl+Shift+Page Down` | `Ctrl+Shift+Page Down` |

## Other keys

- **Menus from the keyboard** (Windows and Linux): Alt and a letter
  opens a menu, for example Alt+F for File. The letter is the first
  free letter of each menu's name in your language.
- **Escape** closes the find bar, the command palette and other small
  windows, and leaves distraction-free mode.
- **Open an address:** Ctrl+click (Cmd+click on macOS) on a web or mail
  address in the text asks to open it.
- **Multiple cursors with the mouse:** Alt+click (Option+click on
  macOS) adds a cursor; Alt+drag (Option+drag) selects a column.

### Help

On macOS, open the Help menu with `Cmd+?`; it has a search field for
menu items.

| Command | Windows and Linux | macOS |
|---|---|---|
| Text³ Help | `F1` | — |

## Notepad++ preset

Text³ is not affiliated with Notepad++. The preset only offers
familiar shortcuts.

Choose **Settings › Keyboard shortcuts › Preset** and then Notepad++.
The preset changes only these commands; all others keep the shortcuts
above, except that Select All Occurrences has none, because Delete Line
takes its keys (as with any command you bind to them yourself). Go to Matching
Bracket likewise has none, because Join Lines takes its keys. "—" means the command has no shortcut in the preset (Ctrl+D
duplicates the line, as in Notepad++). On macOS, Cmd+H is the system's
Hide, so Replace keeps `Cmd+Option+F`, and Fold and Unfold use
`Cmd+Option+Shift+F` and `Cmd+Option+Shift+U`. These are letters, so they
work on every layout (`[` and `]` need Option on Finnish and German
keyboards).

| Command | Windows and Linux | macOS |
|---|---|---|
| Duplicate Line | `Ctrl+D` | `Cmd+D` |
| Select Next Occurrence | — | — |
| Delete Line | `Ctrl+Shift+L` | `Cmd+Shift+L` |
| Join Lines | `Ctrl+J` | `Cmd+J` |
| Move Line Up | `Ctrl+Shift+Up` | `Cmd+Shift+Up` |
| Move Line Down | `Ctrl+Shift+Down` | `Cmd+Shift+Down` |
| Find Next | `F3` | `F3` |
| Find Previous | `Shift+F3` | `Shift+F3` |
| Replace… | `Ctrl+H` | `Cmd+Option+F` |
| Upper Case | `Ctrl+Shift+U` | `Cmd+Shift+U` |
| Lower Case | `Ctrl+U` | `Cmd+U` |
| Unfold All | `Alt+Shift+0` | `Option+Shift+0` |
| Fold | `Ctrl+Alt+F` | `Cmd+Option+Shift+F` |
| Unfold | `Ctrl+Alt+Shift+F` | `Cmd+Option+Shift+U` |
| Complete Word | `Ctrl+Enter` | `Cmd+Enter` |

### Import your Notepad++ shortcuts

If you changed shortcuts in Notepad++, Text³ can read them:

1. Open **Settings › Keyboard shortcuts › Import from Notepad++…**.
2. Choose your Notepad++ `shortcuts.xml`. On Windows it is in
   `%AppData%\Notepad++\shortcuts.xml`.

Text³ tells you how many shortcuts it imported, how many it skipped
(commands Text³ does not have) and how many conflicts are left. The
file is only read, never changed, and can be at most 1 MiB.

## Change a shortcut

1. Open **Settings › Keyboard shortcuts**.
2. Type part of a command name or a key in the search field.
3. Click **Change** next to the command, then press the new shortcut.
   Escape cancels.
4. **Reset** puts the command's default shortcut back.

A shortcut needs Ctrl, Alt or Cmd, or a function key (F1 to F12), so
plain typing is never taken. If another command had the same shortcut,
it loses it, and Text³ shows which command the shortcut moved from.

Your shortcuts are saved with your other settings (see [[Settings]]).
