### Documentation
- The Mac App Store screenshots no longer show spell-check underlines in the Finnish set, and every screenshot is an opaque image of an App Store size.

## Status
- Store screenshots (#429, #430): `shoot.py` sets `spelling_language=en_US` in the scene settings when the interface is not en-US (the samples are English; en-US settings unchanged), and with `--mas` flattens each capture through the new `scripts/screenshots/flatten.swift` (compiled like `winid.swift`): opaque 8-bit sRGB RGB, no alpha, transparent rounded corners laid over the row's nearest opaque pixel, and the display's ICC profile (it named the monitor model) replaced by sRGB. `scripts/store/check_metadata.py` (CI) now checks every `store/mas/*/screenshots/` file: PNG, 1280×800, 1440×900, 2560×1600 or 2880×1800, no alpha (colour type 4/6 or tRNS), at most ten per language. en-US and fi sets retaken and checked by eye.
