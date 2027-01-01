### Changed
- Linux: the `.deb` now recommends `xdg-utils`, which opening links, showing a file in its folder and setting default apps need.

## Status
- #1215: on a server without `xdg-utils` a default-apps test failed because it read what the computer has; the app itself was right. The test now sets that state by hand.
