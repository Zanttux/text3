### Packaging
- The macOS disk image step retries `hdiutil convert` a few times when the runner reports the image as temporarily busy, instead of failing the release build.

## Status
- hdiutil flake (2026-12-01): main b34ca49 Package (macOS, signed) failed with "hdiutil: convert failed - Resource temporarily unavailable"; a re-run passed. `package.py` `run_retrying` (4 tries, 2/4/6 s apart, `-ov`).
