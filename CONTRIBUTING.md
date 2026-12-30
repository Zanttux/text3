# Contributing to Text³

Thank you for helping. Bug reports, testing, translations, documentation
and code are all welcome. Contributions are accepted under the project
licence, MPL-2.0: what you contribute is licensed to everyone under the
same terms as the rest of Text³. There is no CLA.
A theme in `themes/` has the licence named at the top of its file instead. Contributions
from people and AI-assisted contributors go through the same review.

- Questions and ideas: [GitHub Discussions](https://github.com/Zanttux/text3/discussions).
- Bugs: [open an issue](https://github.com/Zanttux/text3/issues/new/choose).
- Security problems: see [SECURITY.md](.github/SECURITY.md), not a public issue.
- The same guide for non-programmers, with more on translations:
  [Contributing and translating](https://github.com/Zanttux/text3/wiki/Contributing-and-translating)
  on the wiki.

## Where to start

Choose a [good first issue](https://github.com/Zanttux/text3/labels/good%20first%20issue)
for a small contribution, or use [GitHub Discussions](https://github.com/Zanttux/text3/discussions)
to ask questions and talk through an idea.

## Start here

1. Install the tools for your system (below).
2. Clone and build Text³.
3. Run the checks once, so you know they pass before you change anything.
4. Pick an issue labelled
   [good first issue](https://github.com/Zanttux/text3/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22)
   and write `/claim` in a comment on it.
5. Make the change on a branch, add a test and a changelog fragment, and
   open a pull request.

For anything larger than a small fix, open an issue first so the change
can be discussed before you spend time on it.

### 1. Tools

On every system: [Git](https://git-scm.com), Rust installed with
[rustup](https://rustup.rs), and Python 3 (for the changelog check).
The Rust version is pinned in `rust-toolchain.toml`; rustup downloads
it on the first build.

- **macOS:** the Xcode command line tools: `xcode-select --install`.
- **Windows:** the Microsoft C++ build tools ("Desktop development with
  C++"), which the rustup installer offers to install.
- **Linux:** a C and C++ compiler. On Debian and Ubuntu:

      sudo apt install build-essential git curl python3

  On other distributions, install the package group that provides `gcc`,
  `g++` and `make`. No `-dev` packages are needed: Text³ loads the X11,
  Wayland, graphics and font libraries when it starts. A normal desktop
  already has them. To run Text³ or its tests on a minimal system
  without a desktop, under Xvfb, install what CI uses:

      sudo apt install xvfb xauth mesa-vulkan-drivers libegl1 libgl1-mesa-dri libxkbcommon-x11-0

### 2. Clone, build and run

```sh
git clone https://github.com/Zanttux/text3.git
cd text3
cargo run -p text3-app -- path/to/file.txt
```

The first build takes several minutes. `cargo run --release -p text3-app`
builds the fast version that is shipped; it takes longer to build. On
macOS, `scripts/macos-bundle.sh release --open path/to/file.txt` builds
and opens the app bundle, so the menu bar shows the right name.

More detail, and where each part of the code lives:
[Build from source](https://github.com/Zanttux/text3/wiki/Build-from-source)
(`docs/wiki/Build-from-source.md`).

### 3. Run the checks

Run these before you open a pull request:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python3 scripts/collate-changes.py --check
```

On Windows, the last one is `py scripts\collate-changes.py --check`.

CI runs the Rust checks on Windows, macOS and Linux, and the changelog
check once. `cargo fmt --all` formats your code; CI runs it with
`-- --check`. The tests also check the translations and the wiki pages in `docs/wiki`.
Please do not turn off or loosen a check to make it pass; ask in the
pull request instead.

### 4. Pick an issue

Issues labelled **good first issue** are small and can be done in a few
hours. They are a mix of documentation, translations and small bugs.
**help wanted** marks larger work where help is welcome. All of it is
volunteer work: the project does not pay for contributions.

To take one, write `/claim` in a comment on the issue. Within about an
hour you are assigned to it and get a reply, so two people do not do the
same work. The first person who asks gets it, and one person can hold two
issues at a time. An issue that already has an assignee is taken. If you
run out of time, say so in the issue and someone else can take it.
The label **in-progress** means the project's own automation or an agent
is already working on the issue; please pick another one.

### 5. Make the change

- Keep a pull request to one issue, and name it in the description
  (`Fixes #123`).
- Add a test. For a bug, a test that fails before your fix.
- Use made-up test files. Never include private documents or secrets.
- Text³ must keep a file's bytes, encoding and line endings unless the
  user changes them. Changes to opening, saving or encodings need tests
  that show this.
- Every text users see goes in `locales/en-US/main.ftl` and is used
  through its message ID. Do not join translated pieces into sentences.
  Add the new message to all 26 `locales/*/main.ftl` files; a machine
  translation is fine. If you cannot, say so in the pull request, and
  the maintainer will add machine translations before merging.
- A new dependency (crate) needs a reason in the pull request: its
  licence, size and start-up cost, and why the code cannot do without it.
  Text³ aims to stay light and fast.
- For a visible change (windows, menus, settings, wording), describe it
  in an issue first; the design review happens there before you build
  it. Add a screenshot to the pull request.
- Say in the pull request if you used AI assistance or code from
  elsewhere.

## Changelog fragment

Do not edit `CHANGELOG.md` or `docs/STATUS.md`. Each pull request adds
one small file, `changelog.d/<short-name>.md`, for example
`changelog.d/font-size-unit.md`:

```
### Fixed
- The Font size setting shows its unit in your language.

## Status
- Font size unit in Fluent (#388); test `font_size_unit_is_localized`.
```

- `### Section`: `Added`, `Changed`, `Fixed`, `Documentation` or another
  existing section of `CHANGELOG.md`.
- Below it, one or more `- ` entries in words users understand.
- `## Status` with at least one `- ` entry: a short technical note for
  `docs/STATUS.md` (what changed, the issue, the tests).

Check it with `python3 scripts/collate-changes.py --check`. Always use
`--check`: without it the script moves all fragments into the changelog,
which only the maintainers do. More in
[changelog.d/README.md](changelog.d/README.md).

## Review translations

Text³ ships in 26 languages. English is the original; Finnish is a draft
and the other 24 are machine translations that need native speakers
(issue [#382](https://github.com/Zanttux/text3/issues/382)).

1. Comment on #382 with the language you are taking.
2. Find the wrong texts in the
   [nightly build](https://github.com/Zanttux/text3/releases/tag/nightly);
   you do not need to build anything for this. Choose your language in
   **Settings › General › Language**, then restart Text³.
3. Edit `locales/<language>/main.ftl`, for example
   `locales/de-DE/main.ftl`. Change only the text after `=`. Keep the
   message ID and variables such as `{ $name }` exactly as they are.
4. To see your changes, build and run Text³ (see [Start here](#start-here)).
5. Open one pull request per language. Say which parts you checked, and
   whether you checked every message.

The wiki page
[Contributing and translating](https://github.com/Zanttux/text3/wiki/Contributing-and-translating)
explains plural forms and how a language counts as reviewed.

## Test on Windows and Linux

Most development happens on a Mac, so reports from Windows and Linux
are especially useful. You do not need to build anything: install the
[nightly build](https://github.com/Zanttux/text3/releases/tag/nightly)
or a release, use it for your normal work, and report what goes wrong.
Useful things to try:

- Opening and saving files in different encodings and line endings,
  large files and log files.
- Display scaling, several monitors, dark and light themes.
- Typing with an input method (Chinese, Japanese, Korean) and using a
  screen reader.
- On Linux: Wayland and X11, GNOME and KDE.

Use the bug form and include the Text³ version (**Help › About Text³**,
or `text3 --version`), the system and its version, and on Linux the
desktop and whether it runs Wayland or X11. The
[Troubleshooting](https://github.com/Zanttux/text3/wiki/Troubleshooting)
page lists what else helps. Attach a small made-up example, never a
private file.

## Review and merging

Decision D41 in [docs/DECISIONS.md](docs/DECISIONS.md):

- Claude, the project's AI maintainer acting as project manager, reviews
  pull requests from contributors and merges them when they pass.
- Every pull request goes through the same gates as Claude's own work
  ([docs/QUALITY_GATES.md](docs/QUALITY_GATES.md)): CI on Windows, macOS
  and Linux, an independent code review, and a design review for visible
  changes.
- The aim is a first response within 24 hours.
- You stay the author of the commit. After the merge you are added to
  [CONTRIBUTORS.md](CONTRIBUTORS.md) and named in the changelog entry and
  the release notes; say so in the pull request if you do not want that.
- The project's owner can veto any merge.

Each new commit is first reviewed automatically; CI for a first
contribution starts after that. A small change that fixes an agreed issue,
and a translation, is merged automatically when the reviews and CI pass.
Other changes, such as new dependencies, build files, file saving or design,
wait for a maintainer. Critique code, not people; see the
[code of conduct](.github/CODE_OF_CONDUCT.md).
