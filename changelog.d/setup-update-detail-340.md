### Changed
- Set Up Text³: the explanation under "Check for updates once a day" is laid out like the explanations in Settings.

## Status
- Set Up window's update detail uses the #334 pattern (#340): `default_apps.rs` now calls `detail_text_at` (top-down, indented to the check box's text, 440 px wrap) instead of `ui.horizontal` + `add_space`; the AccessKit description stays. The new headless test `update_detail_sits_under_the_check_box_text` checks, in en-US, fi-FI and de-DE with the stable and nightly detail, that the detail starts under the check box's text, stays inside the 460 px column, ends above the buttons and is the check box's description; the German and Finnish nightly details wrap. Headless bounds were identical before and after (the window's column is vertical, so the old row did not overlap), so this is a consistency change. No new strings.
