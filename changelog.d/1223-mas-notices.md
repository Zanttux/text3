### Fixed
- The Mac App Store version includes the license and the third-party notices (#1223).

## Status
- #1223: `scripts/package-mas.sh` puts `LICENSE` and `THIRD_PARTY_NOTICES.md` (crates of the `store` build) in the bundle before signing; the 0.2.5 store package lacks them.
