### Changed
- The Mac App Store and Microsoft Store builds no longer show the "Support Text³" note after an update, and Settings there no longer has its check box. The other builds are unchanged.

## Status
- #1262 slice 1 (D69): the Support window's optional purchase (states, Help and About entry, strings in 26 locales) behind `text3_platform::store`, tested with a stand-in. There is no store implementation, so no build shows the purchase yet; StoreKit, Windows.Services.Store, listings and prices are the next slices. G1 review in the issue.
