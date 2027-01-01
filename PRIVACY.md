# Privacy

This policy covers every Text³ build: the free downloads (installer,
portable copy, Linux package), the Microsoft Store version and the Mac App
Store version.

## What Text³ collects

Nothing. Text³ has no advertising, analytics, telemetry or accounts, and
it does not create or send crash reports. Your files stay on your
computer. Remote Markdown resources are never loaded (images from the web
are shown as a note; local images from the document's folder, or from another folder after you
allow it), and
nothing in a document is run. Links you click open in your browser only
after you confirm.

## Network use

The Microsoft Store and Mac App Store versions make no network
connections of their own; the store delivers their updates.

The Mac App Store version can offer an optional support purchase (Help ›
Support Text³…), which goes through Apple's App Store service on your
Mac. Text³ listens to that service from every start, so that an unfinished
purchase is completed: the Mac App Store version may therefore contact
Apple at any start through it, and the service may ask you to sign in. It
also contacts Apple when the window asks for the prices and when you buy.
Apple handles the payment; its privacy policy applies. Text³ sees the
price text and how the purchase ended, and keeps nothing about it.

The Microsoft Store version can offer the same optional support purchase,
which goes through the Microsoft Store's service on your PC. Text³ does not
ask that service anything until you open the window: then it asks for the
prices and for a support purchase of yours that was not finished, which it
completes. It asks again when you buy. Microsoft handles the payment; its
privacy statement applies. Text³ sees the price text and how the purchase
ended, and keeps nothing about it.

The free downloads contact the network only for update checks: when you
choose "Check for Updates", or when you choose Stable releases or Nightly
builds under "Check for updates" in Settings › General (Off by default; on
first start you are asked once, with the box unticked). Text³ then sends
one HTTPS request to api.github.com, at most once a day for the automatic
check, for the newest Text³ release or, with Nightly builds, the
`nightly` build. It identifies itself as `Text3/<version>`; nothing about
you or your files is sent. Text³ does not download or install anything by
itself. GitHub's privacy policy applies to that request.

Printing (File › Print…) goes through your system's print dialog. Text³
sends nothing itself; the system may look for printers on your network
and sends the job to the printer you pick. On macOS the first print asks
"Allow Text³ to find devices on local networks?"; "Don't Allow" keeps
USB and already-added printers working.

## What Text³ keeps on your computer

- **Settings** (`settings`), your themes, extension packages (data only,
  in the `extensions` folder: copied there by you, or installed from a
  folder or `.zip` file you choose; installing runs nothing and uses no
  network; turn off or remove them in Settings › Extensions), spell check words, macros
  and recent files.
- **Crash recovery**: unsaved text, checkpointed so it survives a crash
  or a quit with hot exit. A copy is deleted when the document is saved
  or its changes are discarded.
- **Session**: the list of open files and the window size and place
  (`session`), to reopen them on the next start.
- **Desktop appearance** (Linux, with the Match system theme): the light
  or dark and high contrast preference your desktop last reported
  (`appearance`), so the next start is drawn right from the first frame.
- **Local history**: when you save, a copy of the saved file; up to 50
  versions per file for 30 days, files over 10 MB skipped. Turn it off in
  Settings; File › Clear Local History deletes all copies.
- **Saving in place** (macOS and Linux, when a file cannot be replaced, as
  with a file opened on its own in the Mac App Store version): the old
  contents are copied to `save-backups` in the recovery folder, or next to
  the file, and the file's full path is written beside that copy in
  `save-backups`. Both are removed when the save is over; they stay if the
  save was cut short, failed and could not be undone, or its clean-up
  failed. At a later start Text³ looks at the files concerned: where
  nothing was lost, both are removed; otherwise it asks, and Delete Old
  Text removes them. An ordinary save does not end
  the asking. It ends, by removing the file that holds the path, when the
  dialog about it has been shown and the tab restored with your newer
  unsaved text for that file is then saved to it; the copy still stays until
  you delete it yourself. A save that could not be undone also loses that
  file when you later overwrite the file successfully before quitting, if
  you have not been asked about it.
- **File access** (Mac App Store version only): the sandbox lets Text³
  open only files and folders you chose, so it keeps a record of them
  (`bookmarks` in the settings folder) to reopen them after a restart.
- **System recent documents**: files you open or save are also
  added to the system's list of recent files. On macOS that is the list
  macOS keeps for Text³, which the Dock menu shows; macOS keeps as many as its recent items setting allows;
  Apple menu › Recent Items › Clear Menu clears them. On Windows they go
  to the recent files Windows keeps: the Jump List's Recent and File
  Explorer's Recent (Home), unless "Show recently opened items in Start,
  Jump Lists and File Explorer" is off. Right-click an item in the Jump
  List to remove it; File Explorer › Options › Clear clears them all.
  On Linux they go to the desktop's recent files
  (`~/.local/share/recently-used.xbel`), unless File History is off in
  GNOME's Privacy settings (or `gtk-recent-files-enabled=false` in GTK's
  `settings.ini`); Files › Recent or Settings › Privacy › File History
  clears them. Nothing is added in the portable copy.

These are plain, unencrypted files. On macOS and Linux the recovery and
history folders are readable only by your user account.

## Where it is kept

| Build | Settings | Recovery, session, local history |
|---|---|---|
| Windows download | `%APPDATA%\text3` | `%LOCALAPPDATA%\text3` |
| macOS download | `~/Library/Application Support/text3` | same folder |
| Linux | `$XDG_CONFIG_HOME/text3` (usually `~/.config/text3`) | `$XDG_DATA_HOME/text3` (usually `~/.local/share/text3`) |
| Portable copy | `data/settings` (`data\settings` on Windows) next to the program | `data` next to the program |
| Microsoft Store | `%LOCALAPPDATA%\Packages\<package>\LocalState\settings` | that `LocalState` folder |
| Mac App Store | `~/Library/Containers/io.github.zanttux.text3/Data/Library/Application Support/text3` | same folder |

`TEXT3_CONFIG_DIR` and `TEXT3_RECOVERY_DIR` move the settings and the
recovery folder (the session and local history sit next to the recovery
folder).

## Removing it

Uninstalling the Microsoft Store version removes all of its data (its
folder under `%LOCALAPPDATA%\Packages`). The other builds leave your data when the app is
removed: delete the folders above yourself (for the Mac App Store
version, its folder under `~/Library/Containers`). A portable copy keeps
everything in its own folder.

## Earlier versions

Versions published under the previous name kept their data in their own
folders. On its first start Text³ copies them (settings, macros, themes,
recent files, crash recovery, session and local history) into its own
folders, without overwriting anything already there, and leaves the
earlier folders unchanged. Nothing is sent anywhere; delete the old
folders yourself once you no longer need the earlier version. Portable
copies and the store versions skip this.

GitHub and sponsor platforms have their own privacy policies.

The website footer shows a ProductsBoost badge loaded from
productsboost.com, so visitors' browsers request that image from their
server; ProductsBoost's privacy policy applies to that request. The
application itself never contacts it.
