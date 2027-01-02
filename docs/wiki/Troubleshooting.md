# Troubleshooting

## Text³ does not start, or the window is blank or flickers

This is usually the graphics driver, and mostly happens on Windows and
Linux in virtual machines, over remote desktop or with old drivers.

Text³ draws its window with the graphics card:

| System | How Text³ draws |
|---|---|
| Windows | OpenGL. If OpenGL cannot start, Text³ starts again with Direct3D (through wgpu) and remembers that for this version. |
| Linux, X11 | Text³ draws its windows itself on the processor, without a graphics driver. Where an earlier start of the same version fell back to Vulkan, it goes on with that until the next version. |
| Linux, Wayland | OpenGL. If OpenGL cannot start, Text³ starts again with Vulkan (through wgpu) and remembers that for this version. |
| macOS | Metal. There is no other choice. |

On Windows and Linux you can choose the renderer yourself with the
environment variable `TEXT3_RENDERER`:

- `TEXT3_RENDERER=wgpu`: Direct3D on Windows, Vulkan on Linux.
- `TEXT3_RENDERER=glow`: OpenGL.
- `TEXT3_RENDERER=cpu`: no graphics driver at all (Linux with X11, where
  this is the default). In a very large window on a slow processor,
  `=glow` can scroll more smoothly.

Windows, in Command Prompt:

```bat
set TEXT3_RENDERER=wgpu
"%LOCALAPPDATA%\Programs\Text3\text3.exe"
```

Windows, in PowerShell:

```powershell
$env:TEXT3_RENDERER = "wgpu"
& "$env:LOCALAPPDATA\Programs\Text3\text3.exe"
```

Linux:

```sh
TEXT3_RENDERER=wgpu text3
```

If one of them works and the other does not, please
[report it](https://github.com/Zanttux/text3/issues/new/choose) with
your graphics card and driver.

When Text³ has fallen back to wgpu by itself, it writes a file called
`renderer` in your settings folder (see [[Settings]]). Delete it to make
Text³ try OpenGL again; a new version of Text³ also tries OpenGL again.

On Windows, Text³ starts loading the OpenGL driver on a second thread
while it reads its settings, and prepares its keyboard tables while
that driver loads, so the window appears sooner. If Text³ stops
starting with OpenGL, or the keyboard behaves differently right after
start, after an update, try once with `TEXT3_GL_WARM=0` (set like
`TEXT3_RENDERER` above), which turns both off, and tell us whether it
helped. Only the exact value `0` turns it off; any other value leaves
it on.

## The title bar has the wrong colour (Windows)

On Windows, Text³'s title bar follows the theme: dark for dark themes,
light for light ones. If it does not on your PC, the title bar report
helps us find out why:

1. Quit Text³.
2. In Command Prompt:

   ```bat
   set TEXT3_DEBUG_TITLEBAR=1
   "%LOCALAPPDATA%\Programs\Text3\text3.exe"
   ```

3. Switch to another window and back, change the theme once, then quit
   Text³.
4. The report is `%TEMP%\text3-titlebar.txt`. Attach it to a
   [bug report](https://github.com/Zanttux/text3/issues/new/choose).

The report contains Text³'s version and renderer, your Windows version
and colour settings, the graphics files Text³ has loaded, your theme
choice and what Windows reported about the window at each step. It
contains no text from your files. Only the value `1` turns the report
on; spaces around it are ignored.

## Logs and error messages

Text³ keeps no log file and sends nothing anywhere. Problems are shown
in the status bar at the bottom of the window or in a dialog.

On macOS and Linux, start Text³ from a terminal to see the few messages
it prints there, for example when the recovery folder cannot be used:

- macOS: `/Applications/Text³.app/Contents/MacOS/text3`
- Linux: `text3`

## Common messages

| Message | What to do |
|---|---|
| "… changed on disk" | Another program changed the file after you opened it. Overwrite replaces those changes with your text. To keep both versions, cancel and use **File › Save As…**. |
| "… is read-only" | Use **File › Save As…** to save a copy elsewhere. |
| "… was not saved: the disk is full" | The file on disk is unchanged and your text is still in the tab. Free some space, or save elsewhere with Save As. |
| "… was not saved: you do not have permission to write it there" | Use Save As to save it elsewhere. |
| "… is not UTF-8 or UTF-16 text" | Choose the file's encoding with **File › Encoding › Reopen with Encoding…**. |
| "Spell check needs a Hunspell dictionary" | See [[Spell check]]. |
| A theme file is listed under Open Themes Folder | See [[Make your own theme]]. |

## Start without the last session

If a file from the last session causes trouble at start, set the
environment variable `TEXT3_NO_SESSION` (to any value) for one start.
Text³ then opens without reopening the last session's files. Unsaved
text that Text³ kept is not deleted.

## Reset all settings

Quit Text³ and rename or delete your settings folder (see [[Settings]]).
Text³ starts with the default settings and creates the folder again.
Your own themes, dictionary and saved macros are in that folder too, so
keep a copy if you want them.

## macOS: "Text³ cannot be opened"

The macOS downloads are signed and notarized, so this should not
happen. If it does, open Text³ once, then choose Open Anyway in System
Settings › Privacy & Security.

## Windows: "Windows protected your PC"

The Windows downloads are not signed yet. Choose **More info**, then
**Run anyway**.

## Report a problem

Open an issue on [GitHub](https://github.com/Zanttux/text3/issues/new/choose).
Please include:

- The version: **Help › About Text³** (on macOS,
  **Text³ › About Text³**),
  or `text3 --version`.
- Your operating system and its version.
- What you did, what you expected and what happened.

Never attach files with private or secret content; a small made-up
example that shows the problem is best.
