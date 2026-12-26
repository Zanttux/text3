### Fixed
- Update check and support note: pre-release versions now compare numerically per SemVer, so `nightly.10` is newer than `nightly.9` (#925).
## Status
- #925: `update.rs` `cmp_pre` implements SemVer §11 (numeric identifiers as numbers, numeric before alphanumeric, shorter list first); test added to `version_parsing_and_order`. No UI strings.
