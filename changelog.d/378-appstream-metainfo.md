### Added
- Linux: the .deb installs an AppStream metainfo file, so software centres can show Text³ with a description in all 26 interface languages, screenshots, links and release history (#378).
## Status
- #378: `packaging/linux/io.github.zanttux.text3.metainfo.xml`, installed to `/usr/share/metainfo` by `scripts/package.py`. Texts reuse the store listing (no new wording); `scripts/test_metainfo.py` checks the id against the desktop entry, all 26 languages, the current release and the .deb layout, and runs `appstreamcli validate` where it is installed (the CI job with the script tests installs it; it passes with AppStream 1.0.2 on Ubuntu 24.04). Screenshots are the macOS ones; Linux screenshots (#900) and the Flathub submission (#782) are not done.
