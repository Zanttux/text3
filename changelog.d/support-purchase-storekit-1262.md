### Added
- Mac App Store build: the optional support purchase in Help › Support Text³… goes through the App Store. It unlocks nothing. It can be bought once the two products are approved in App Store Connect.

## Status
- #1262 slice 2: StoreKit 1 implementation (`store/macos.rs`, `objc2-store-kit` in store builds only), tested with made-up store objects. Not tried with the App Store: products, TestFlight run and the network entitlement question are open (docs/APP_STORE.md, "Support purchase"). Start-up time and memory of the store build were not measured: connecting asks Apple, so it was not run.
- The "could not reach the store" line no longer tells to check the connection, as it also shows when the store has no products (26 locales).
