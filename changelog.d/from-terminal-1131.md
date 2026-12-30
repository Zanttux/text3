### Added
- From a terminal: `text3 file:12:5` opens a file at a line and column, `text3 -` opens what another program prints, and `text3 --wait file` returns when the file is closed, so that Text³ can be the editor of Git and other programs (#1131).

## Status
- #1131: shell/from_terminal.rs. A waited-for window neither reads nor writes the session, leaves other unsaved texts in the recovery folder alone and asks about unsaved text although hot exit is on.
- Feature survey of 2026-12-30 (docs/PRODUCT.md): #1130 to #1139.
