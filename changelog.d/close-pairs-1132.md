### Added
- Typing a bracket or quote in code, configuration and data files closes it, and with text selected puts it around the text. Settings › Editor › **Close brackets and quotes automatically** turns it off (#1132).

## Status
- #1132: only a closing character Text³ put in is typed over or removed with the opening one, until the caret leaves the pair. All carets pair or none does. `'` does not close in Rust (lifetimes), JSON, Batch and CMake; backticks close only where the language quotes with them. In Vim's Insert mode `.` repeats what was typed, so text left before the closing character is repeated without it; with a count nothing is closed. While the highlighting is behind, more than 50 carets type plainly. In a string without its closing quote brackets still close. Not tried with real dead keys or input methods.
- #1132: the Settings window opens 560 instead of 480 px tall, less in a smaller main window, so that Editor fits without scrolling in English.
