### Added
- Tools › Convert: Base64 Encode and Decode, URL Encode and Decode, Convert
  Timestamp (UTC) and (Local), and Insert UUID. They work on every selection
  (the whole document when nothing is selected), in one undo step; if any
  selection cannot be converted nothing changes and the status bar says why.

## Status
- #926: Smart Actions added as pure functions in `text3-tools::convert`
  (written from the RFCs, no new crates; UUID bits come from the standard
  library's randomly keyed hasher) and a local UTC offset shim in
  `text3-platform`. 17 new strings in all 26 locales. No benchmarks taken:
  nothing runs before first paint and no typing path changed.
- #926 review fixes: read-only documents are left alone, Base64 decode keeps
  surrounding white space and accepts wrapped lines, UUIDs use the system
  random source (`getrandom`, already in the tree), wiki describes the
  timestamp rules and the Windows daylight-saving limit.
