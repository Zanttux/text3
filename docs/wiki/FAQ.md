# FAQ

## Is Text³ free?

Yes. Every feature is free for everyone, and the source code is open
under the Mozilla Public License 2.0. If Text³ is useful to you, you can
support it through [GitHub Sponsors](https://github.com/sponsors/Zanttux);
sponsors get no special influence over the project.

## Why do the store versions cost 4.99 € when the GitHub downloads are free?

The Mac App Store and Microsoft Store versions are a way to support
Text³ if you like to buy through a store. Each costs 4.99 € (or the
store's nearest price in other currencies), once, with no in-app
purchases. They have exactly the same features as the free downloads
on GitHub; the only differences are that the store installs and
updates them, so they have no update check of their own (see
[[Settings]]). Neither store listing is live yet; both are coming. The
free downloads stay free (see [[Install]]).

## Does Text³ collect data or need an account?

No. Text³ works offline, has no accounts, ads or telemetry, and your
files never leave your computer. The only network use is the update
check, which is off until you turn it on (see [[Install]]); the store
versions have none. The full
privacy policy is in
[PRIVACY.md](https://github.com/Zanttux/text3/blob/main/PRIVACY.md).

## Which systems does Text³ run on?

Windows 10 and 11 (x64), macOS 11 or later on Apple Silicon, and Linux
on x86-64. See [[Install]]. Every change is built and tested
automatically on all three.

## Why does Windows warn about the download?

The Windows downloads from GitHub are not signed yet. Signing for
open-source projects is offered by the SignPath Foundation, which
declined Text³ for now because the project is still new; the project
will apply again later. Until then Windows SmartScreen may show
"Windows protected your PC" the first time you run the installer.
Choose **More info**, then **Run anyway**. The Microsoft Store version,
once it is listed, is signed by Microsoft through the store.

The macOS downloads are signed with an Apple Developer ID and notarized
by Apple, so macOS opens them without a warning. See [[Install]] and
[[Troubleshooting]].

## Why not VS Code, Notepad++, Sublime Text or Zed?

They are good editors, and if one suits you, keep using it. Text³ is
for people who want something different:

- **VS Code** is a development environment built on web technology,
  with an extension platform. Text³ is a native file editor: you open a
  file and edit it. In our measurements on a Mac, Text³ showed its
  window in about a third of the time VS Code took and used about a
  seventh of its memory with a 100 MB file open. VS Code was faster in
  other tests: typing (19 ms against 22 ms from key press to screen)
  and Page Down in a 10 MB file (7.4 ms against 20 ms). The method and
  all numbers are in
  [docs/PERFORMANCE.md](https://github.com/Zanttux/text3/blob/main/docs/PERFORMANCE.md).
- **Notepad++** runs only on Windows
  ([notepad-plus-plus.org](https://notepad-plus-plus.org)). Text³ runs
  on Windows, macOS and Linux, has a Notepad++ shortcut preset, and can
  import your Notepad++ shortcuts (see [[Keyboard shortcuts]]).
- **Sublime Text** is closed source and needs a paid licence for
  continued use ([sublimetext.com/buy](https://www.sublimetext.com/buy)).
  Text³ is open source and free, with every feature included.
- **Zed** is built for working on code projects, with built-in AI and
  collaboration features ([zed.dev](https://zed.dev)). Text³ is
  file-first, has no built-in AI features and has no accounts at all.

What Text³ adds for everyday files: Markdown preview with diagrams, a
log viewer for files of any size, tree and grid views for JSON, XML,
YAML and CSV that keep your formatting, and saving that leaves bytes,
encodings and line endings exactly as they were.

## How is Text³ made?

Text³ is written by Claude, an AI model by Anthropic, working as the
developer under the direction of the project's founder, who decides
what Text³ becomes.

The work is organised like a small software team, with each role
played by a separate Claude agent:

- A project manager keeps the list of issues, assigns them and merges
  finished work.
- Developers build one issue at a time, with tests and translations.
- A UI designer reviews every visible change before it is built.
- A QA and performance tester measures each change against the
  previous version, so Text³ does not become slower or heavier
  unnoticed.
- A reviewer reads each change in a fresh context, without the author's
  explanation, and reports problems.

## Who reviews the work?

Every change is a public pull request on GitHub. Before it is merged it
must pass the automated tests on Windows, macOS and Linux, and changes
beyond small fixes get a review from the separate reviewer agent. The
project manager agent merges routine changes once the tests and the
reviewer agent pass.

The founder sets the direction, decides the questions reserved for
the owner, and approves signed and app store releases. Nightly builds
and pre-releases are published automatically by the build system. The
rules are in
[AI_POLICY.md](https://github.com/Zanttux/text3/blob/main/docs/AI_POLICY.md)
and
[docs/AUTONOMY.md](https://github.com/Zanttux/text3/blob/main/docs/AUTONOMY.md).
Text³ discloses AI involvement openly, in the README and in
**Help › About Text³**.

Human contributions are welcome and go through the same review (see
[[Contributing and translating]]).

## Does Text³ have plugins?

No. Text³ has no plugin system.

## Does Text³ have AI features?

No. The editor has no built-in AI features.

## Where are my unsaved changes?

Text³ keeps a copy of unsaved text while you work, and keeps unsaved
tabs when you quit. They come back on the next start. See
[[Getting started]] and, for the folders, [[Settings]].

## How do I say the name?

"Text Cubed". In file names, commands and web addresses it is written
`text3`.
