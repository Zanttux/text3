### Documentation
- The README lists for each platform whether the download is signed, in the same words as the website: macOS is signed and notarized, Windows and Linux are not signed (#372).

## Status
- #372: README signing list matches `dl_sign` in website/build.py, held together by a test in scripts/test_website_build.py. The website text was already right and is unchanged. The signing policy now says SignPath declined (2026-12-03), the wiki Install page says the Linux packages are not signed, and the README links 0.2.6. No app strings, so no locale changes.
