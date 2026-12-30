### Fixed
- In a Flatpak, Move to Trash puts the item in the user's own trash, where the
  file manager shows it, and the system's fonts and spelling dictionaries are
  found (#782).

## Status
- #782: `scripts/make-flatpak.py` writes the Flathub manifest; the Package
  workflow builds, installs and starts it on pull requests that change
  packaging. Not submitted to Flathub: that is the owner's step at launch.
