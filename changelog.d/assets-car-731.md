### Changed
- macOS: the download is about 0.7 MB smaller; the app icon catalog no longer holds the same 1024 px image twice. The icon looks the same.

## Status
- #731: `scripts/car_dedupe.py` drops the duplicate flattened 1024 px bitmap that actool writes into `Assets.car` (1.75 to 1.03 MB). A Dock, Finder and Get Info check on macOS 26 is still pending.
