# Build from source

Text³ is written in Rust. Building it yourself needs no accounts or
keys.

## What you need

- [Git](https://git-scm.com).
- Rust, installed with [rustup](https://rustup.rs). The Rust version
  Text³ uses is pinned in `rust-toolchain.toml`; rustup downloads it
  the first time you build.
- Windows: the Microsoft C++ build tools, which the rustup installer
  offers to install.
- macOS: the Xcode command line tools (`xcode-select --install`).
- Linux: a C and C++ compiler (on Debian and Ubuntu, the
  `build-essential` package). No `-dev` packages are needed: Text³
  loads the X11, Wayland, graphics and font libraries when it starts.
  On a minimal system without a desktop, install
  `libxkbcommon-x11-0 libegl1 libgl1-mesa-dri mesa-vulkan-drivers`.

## Build and run

```sh
git clone https://github.com/Zanttux/text3.git
cd text3
cargo run --release -p text3-app -- path/to/file.txt
```

The program is then in `target/release/` (`text3`, or `text3.exe` on
Windows).

On macOS, build and open the app bundle, so the app name and the menu
bar are right:

```sh
scripts/macos-bundle.sh release --open path/to/file.txt
```

## Run the checks

These are the checks every change must pass:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The tests also check this wiki: the shortcut tables on
[[Keyboard shortcuts]] must match the real shortcuts, menu and Settings
paths written in bold must exist, the example on
[[Make your own theme]] must load, and links between pages must work.

## Packages

`scripts/package.py` builds the installer and the portable archive for
the system you run it on (Windows setup, macOS `.dmg`, Linux `.deb`),
unsigned. The official downloads are built the same way by GitHub
Actions; see [[Install]].

## Where to look in the code

| Folder | What is there |
|---|---|
| `crates/text3-app` | The application: window, menus, settings, themes |
| `crates/text3-core` | The document model, editing, search; no user interface |
| `crates/text3-io` | Reading and saving files, encodings, recovery, local history |
| `crates/text3-language` | Language detection and syntax highlighting |
| `crates/text3-markdown` | Markdown parsing and Mermaid diagrams |
| `crates/text3-tools` | JSON, XML, YAML and CSV tools, comparison |
| `crates/text3-i18n` | Interface translations |
| `crates/text3-platform` | Windows, macOS and Linux specific code |
| `locales` | The translation files, one folder per language |
| `docs/wiki` | These wiki pages |
