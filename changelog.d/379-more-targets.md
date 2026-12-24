### Added
- Downloads for more platforms: the Package workflow now also builds Windows Arm64, Linux Arm64 and an Intel Mac package (signed and notarized like the Apple silicon one) natively on GitHub's runners. README and website list all six; the three new ones are built and tested in CI but not yet tried by a person.
## Status
- #379: package.yml matrix gains ubuntu-22.04-arm, windows-11-arm and macos-15-intel; package-macos-signed is a two-arch matrix (artifacts text3-macos-signed-<arch>); publish downloads by pattern. Locally x86_64-apple-darwin cross-builds on the Apple silicon Mac. Not run on hardware.
