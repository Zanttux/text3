# Install

Text³ is in early development (pre-alpha). The downloads here are free,
with every feature included.

This wiki describes the latest nightly build. A release may not have
everything described here yet.

## Nightly builds and releases

There are two kinds of builds, both on the
[GitHub releases page](https://github.com/Zanttux/text3/releases):

- **Nightly** ([download](https://github.com/Zanttux/text3/releases/tag/nightly)):
  built automatically from every change to the code and replaced by the
  next one. It has the newest fixes and features, but is not tested
  like a release.
- **Versioned releases**, such as v0.2.2: a fixed version with release
  notes. While Text³ is pre-alpha, these are also marked as
  pre-releases.

Both are built by the same automated process.

## Which file to download

The version number is part of each file name (shown here as `…`).

| System | Installer | Portable copy |
|---|---|---|
| Windows 10 or 11 (x64) | `text3-…-windows-x86_64-setup.exe` | `text3-…-windows-x86_64-portable.zip` |
| macOS 11 or later (Apple Silicon) | `text3-…-macos-aarch64.dmg` | `text3-…-macos-aarch64-portable.zip` |
| Linux (x86-64) | `text3_…_amd64.deb` | `text3-…-linux-x86_64-portable.tar.xz` |

Other systems, such as Intel Macs, Windows on ARM and 64-bit ARM
Linux, have no download yet; you can
[[build Text³ from source|Build-from-source]].

## Windows

1. Run `text3-…-windows-x86_64-setup.exe`.
2. The Windows build is not signed yet, so Windows SmartScreen may
   warn about an unrecognized app. Choose **More info**, then
   **Run anyway**.
3. The installer is per user and does not need administrator rights.
   It installs into `%LOCALAPPDATA%\Programs\Text3`. It can also add
   Text³ to "Open with" in File Explorer.

To uninstall, use Settings › Apps › Installed apps in Windows.

## macOS

1. Open `text3-…-macos-aarch64.dmg` and drag Text³ to Applications.
2. The macOS builds are signed with an Apple Developer ID and notarized
   by Apple, so they open normally.

If macOS still blocks the first start, open Text³ once, then choose
Open Anyway in System Settings › Privacy & Security.

To uninstall, move Text³ from Applications to the Trash.

## Linux

The Linux packages are not signed.

Install the `.deb` package (Debian, Ubuntu and related systems):

```sh
sudo apt install ./text3_*_amd64.deb
```

Then start Text³ from your applications menu or with `text3` in a
terminal. To uninstall: `sudo apt remove text3`.

On other distributions, use the portable copy.

## Portable copies

A portable copy runs without installing, for example from a USB stick:

1. Unpack the `-portable` archive anywhere.
2. Start `text3` (Windows: `text3.exe`; macOS: Text³ in the unpacked
   folder).

Next to the program is a file called `text3-portable`. While it is
there, Text³ keeps its settings, recovery copies and local history in a
`data` folder beside the program instead of your user profile. Delete
`text3-portable` to use your user profile instead.

## Check a download

Each file has a SHA-256 checksum beside it (`.sha256`), and
`SHA256SUMS` lists them all. To check a file:

- Windows (PowerShell): `Get-FileHash text3-…-setup.exe`
- macOS: `shasum -a 256 text3-…-macos-aarch64.dmg`
- Linux: `sha256sum -c SHA256SUMS --ignore-missing`

Compare the result with the checksum on the release page.

## Open files from your file manager

- Windows and Linux: `text3 --register` adds Text³ to "Open With" for
  your user; `text3 --unregister` removes it.
- macOS: nothing is needed; once Text³ is in Applications, Finder
  offers it in Open With.
- To make Text³ the app that opens certain file types, use
  **Settings › General › Default apps** or
  `text3 --default-apps=plain,markdown,code,data,web` (choose any of
  those groups). On Windows, Text³ opens Windows Settings, where you
  pick Text³ for each file type yourself.

## Updates

Text³ does not update itself. To learn about new versions:

- Choose **File › Check for Updates…** (on macOS,
  **Text³ › Check for Updates…**). Text³ asks GitHub whether a newer
  release exists and links to it. The Mac App Store and Microsoft Store
  versions do not have this command or the setting below: the store
  updates them.
- Or choose Stable releases or Nightly builds in
  **Settings › General › Check for updates** for a daily check. It is
  off by default.

Text³ never downloads or installs anything by itself; you download the
new version as above. Your settings are kept.
