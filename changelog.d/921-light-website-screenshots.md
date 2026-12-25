### Website
- The website shows light-theme screenshots (split editor, find and replace, Markdown, CSV and the top image) to visitors whose system uses a light colour scheme; dark scheme visitors keep the dark ones. Only one of the two is downloaded.
## Status
- #921: shoot.py gained `--theme light` (writes `<scene>-light.png` and `-800/-1600.webp`); website/build.py serves the feature shots as `<picture>` with a `prefers-color-scheme: light` source; the hero is now the light Markdown capture (the old light Rust capture is no longer used by the page). Light PNGs are not committed (regenerate with shoot.py).
