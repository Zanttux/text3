### Security
- Linux: a crafted message on the accessibility bus could cut Text³ off from
  the screen reader or use up its memory. Fixed by `zbus` 5.19.2
  (RUSTSEC-2026-0740).

## Status
- `zbus` 5.19.2 for RUSTSEC-2026-0740, no exception in `deny.toml`. The new
  version was not run on a Linux desktop; CI builds and tests it.
