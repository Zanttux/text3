### Fixed
- The nightly build is published again: the Windows zip had grown past its size limit. It is now packed harder and holds the same files (#1150).

## Status
- #1150: every Package run on main failed from #1143 on (Windows x86-64 zip 13.53 MB, limit 13.5 MB), so the nightly stayed at 93799be. package.py packs the Windows zips with the runner's 7-Zip (Deflate) and reads them back; the limit is unchanged.
