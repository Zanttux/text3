### Added
- Microsoft Store build: the optional support purchase in Help › Support Text³… goes through the Microsoft Store. It unlocks nothing. It can be bought once the two add-ons are published in Partner Center.

## Status
- #1262 slice 3: Windows.Services.Store implementation (`store/windows.rs`, decisions in `store/addons.rs`, tested with a made-up store), developer-managed consumables because the submission API refuses Store-managed ones. Not run on Windows or against the Store: add-ons are not created yet (docs/RELEASE.md, "Support purchase in the Microsoft Store").
