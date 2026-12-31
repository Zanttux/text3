### Changed
- The portable package for macOS is packed tighter, so the download is smaller (#1176).

## Status
- #1176: the Package run on main failed because the macOS arm64 zip passed its 13.5 MB limit after many small additions. The zip is now made by 7-Zip as on Windows (#1150); the limit is unchanged.
