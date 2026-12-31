### Added
- Extension packages can declare text commands (`api = 1`, `command.1` to `command.16` and one WebAssembly file, `code/commands.wasm`, of at most 4 MB). Such a package installs, and the install dialog and Settings › Extensions show the names of its commands. The commands cannot be run yet, and the dialog says they are not available; the package's languages, themes and recipes work as before (#1209).

## Status
- Extension commands (#944 part 2, #1209): the package format, its limits and the list of names are in. Nothing runs: the app does not link the sandbox yet; the picker, palette rows, running, preview, Cancel, errors and G2 of the engine are next.
