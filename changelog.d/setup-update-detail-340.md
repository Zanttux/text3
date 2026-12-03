### Changed
- Set Up window: the update explanation now uses the same layout code as Settings; no visible change.

## Status
- Set Up window's update detail uses the #334 helper (#340), an internal change: `default_apps.rs` calls `detail_text_at` (top-down, indented to the check box's text, 440 px wrap) instead of `ui.horizontal` + `add_space`; the AccessKit description stays, and the window's width is the shared `SETUP_WIDTH`. Headless bounds and release-build screenshots were identical to main. The new headless test `update_detail_sits_under_the_check_box_text` checks, in en-US, fi-FI and de-DE with the stable and nightly detail, that the detail starts under the check box's text, stays inside `SETUP_WIDTH`, ends above the buttons and is the check box's description; every nightly detail wraps. No new strings.
