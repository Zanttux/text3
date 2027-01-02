# Mac App Store build (#79, #1262)

Text³ in the Mac App Store is free, with an optional support purchase
inside the app that unlocks nothing (D69). The source stays MPL-2.0 and
the store build has every feature of the free download; the store brings
automatic updates. History: the owner first asked (2026-11-28, #79) for a
paid "support build", which D69 replaced on 2027-01-01. On that day
version 0.2.6 is set to manual release and is not live, and the two
support products are not on sale yet.

## What differs from the free download
| | Free download (Developer ID) | Mac App Store |
|---|---|---|
| Bundle id | unchanged from earlier versions, so upgrades keep settings (`MAC_BUNDLE_ID`, docs/COMPATIBILITY.md) | `io.github.zanttux.text3` (new store app) |
| Build | default features | `--features store` |
| Updates | optional GitHub check (off by default) | the App Store; no update check (the system's store service may contact Apple at any start, see "Support purchase") |
| Sandbox | no | yes: files the user opens (open panel, Finder, drag and drop) |
| Default apps, `--register` | offered | not offered (handled by macOS) |
| Signing | Developer ID + notarization | Apple Distribution + Mac Installer Distribution, App Store review |

The store app and the download are separate apps with separate settings.

## Done (2026-11-28)
- `store` Cargo feature and `text3_app::STORE`: hides the update check
  (menus, palette, Settings, start-up), the default-app offer and shell
  registration; CLI explains instead.
- `packaging/macos/store.entitlements`: app sandbox,
  user-selected read-write files, app-scoped bookmarks, printing
  (`com.apple.security.print`, #535). No network.
- `scripts/package-mas.sh`: builds the store flavour, sets the bundle id
  and build number, embeds the provisioning profile, signs the app with
  entitlements and the hardened runtime, wraps it in a signed `.pkg`.
- Info.plist: `LSApplicationCategoryType` (Developer Tools) and
  `ITSAppUsesNonExemptEncryption = false` (HTTPS only).
- Apple side (owner signed in to Chrome): App ID
  `io.github.zanttux.text3`; Apple Distribution and Mac Installer
  Distribution certificates (keys generated locally, never uploaded);
  provisioning profile "Text3 Mac App Store"; App Store Connect app record
  **Text³** (macOS, English (U.S.), SKU `text3-macos`). The Paid Apps
  agreement, bank account, tax forms and EU trader (DSA) status were
  already active.
- Checked: Text³ starts and draws in the sandbox (325 ms to the first
  window launched through Launch Services).

- Saving (#1246): the sandbox gives access to the file the user chose, not
  to its folder, so no temporary file can be made there. Up to and
  including 0.2.7, Save and Save As are expected to fail for such files:
  **no store version before this fix is to be released** (0.2.6 is set
  to manual release and is not live). Now a
  file is written in place behind a backup, and a new one directly under
  its own name; the same goes for exported settings. Writing in place is
  not atomic: after a crash meanwhile the old text is only in the backup,
  in the app's container (#1245). Tested under `sandbox-exec` with a
  profile that imitates this one limit
  (`files_the_user_chose_are_saved_in_a_sandbox`). Not checked yet: the
  signed store build with the open and save panels, files from Finder, and
  after a restart.

- Not in the store build yet: File › Export as PDF… (#537). It writes
  through `NSItemReplacementDirectory` and `replaceItemAtURL:` so that
  it stays within the save panel's grant, but it has not been checked in
  the sandbox yet; `menu::exports` hides it there until then
  (`text3_app::MAC_STORE`; the Microsoft Store MSIX has it, #687).
  Printing itself is in the store build (`com.apple.security.print`).

## Still to do
Engineering (Claude):
1. ~~Security-scoped bookmarks for Open Recent, session restore and hot
   exit~~ (done: `text3_app::bookmarks`).
2. ~~Show in Finder through NSWorkspace~~ (done).
3. ~~Find in Folder and Goto Anything on a folder the user chose (folder
   bookmark)~~ (done, #229). Choosing a folder keeps a read-write
   security-scoped bookmark for it in the same `bookmarks` file; the
   existing start-up `bookmarks::restore` resolves it, starts access and
   refreshes stale ones, so the folder and every file in it work again
   after a restart. When Search or Goto Anything meets a folder the
   sandbox refuses (`bookmarks::needs_grant`: `read_dir` fails with
   permission denied), Find in Folder says so and opens the open panel at
   that folder with a message; Goto Anything shows a "Choose Folder…"
   row. Checked in a real sandbox (an ad-hoc signed bundle with the store
   entitlements running the test binaries): an unchosen folder is refused
   (`sandbox_refuses_a_folder_not_chosen`, run by hand) and the folder
   bookmark round trip works. Not checked yet: the open-panel grant and
   the restart in the signed store build by a person.
4. ~~CI job for `v*` tags~~ (done: `package (Mac App Store)` in
   `.github/workflows/package.yml`, see "Uploading a build" below).
5. ~~Store listing texts, screenshots, privacy answers, age rating~~
   (done in the repository, #225: see "Store listing" below). Entering
   them in App Store Connect is a manual step that remains; the privacy
   and age-rating answers have no API.
6. ~~An in-app link to the privacy policy~~ (done, #226: About has a
   "Privacy policy" link to the PRIVACY.md address below, on every
   build, behind the usual link confirmation). App Review guideline
   5.1.1(i) asks for one inside the app, not only in the listing.

Owner decisions:
- ~~**Price**~~ decided: free, with an optional support purchase that
  unlocks nothing (D69, replaces the 4.99 € of D31); every feature
  identical to the free download. The price is 0 € since 2027-01-01.
- Submitting for review, once the build and listing are ready.

## Store listing (#225)
Texts for every interface language are in `store/mas/<code>/`, one folder
per App Store Connect localization, in the folder layout of fastlane
`deliver` (`name.txt`, `subtitle.txt`, `description.txt`, `keywords.txt`,
`promotional_text.txt`, `release_notes.txt`). English is the source;
Finnish is a draft by Claude; the other 24 are machine translations by
Claude, accepted like the interface (D24) and open to corrections.
`scripts/store/check_metadata.py` (in CI, job `cargo-deny`) checks that
every interface language has a folder with every file and that each text
is within the limits: name and subtitle 30 characters, keywords 100
(comma-separated, no spaces), promotional text 170, description and
release notes 4000; and that the screenshots are of an App Store size,
without alpha (below).

The listing describes the store build only: no update check, command-line
registration or default-app offer, and no claim about folder search until
item 3 has been tried by a person in the signed store build. Update `release_notes.txt` in all languages
for each submitted version.

### Languages
All 26 interface languages have an App Store localization (Apple's list
of locale shortcodes, checked 2026-11-28); none is missing.

| Interface | App Store | | Interface | App Store |
|---|---|---|---|---|
| cs-CZ | `cs` Czech | | it-IT | `it` Italian |
| da-DK | `da` Danish | | ja-JP | `ja` Japanese |
| de-DE | `de-DE` German | | ko-KR | `ko` Korean |
| el-GR | `el` Greek | | nb-NO | `no` Norwegian |
| en-US | `en-US` English (U.S.), primary | | nl-NL | `nl-NL` Dutch |
| es-ES | `es-ES` Spanish (Spain) | | pl-PL | `pl` Polish |
| fi-FI | `fi` Finnish | | pt-BR | `pt-BR` Portuguese (Brazil) |
| fr-FR | `fr-FR` French | | pt-PT | `pt-PT` Portuguese (Portugal) |
| hu-HU | `hu` Hungarian | | ro-RO | `ro` Romanian |
| id-ID | `id` Indonesian | | ru-RU | `ru` Russian |
| sv-SE | `sv` Swedish | | tr-TR | `tr` Turkish |
| uk-UA | `uk` Ukrainian | | vi-VN | `vi` Vietnamese |
| zh-CN | `zh-Hans` Chinese (Simplified) | | zh-TW | `zh-Hant` Chinese (Traditional) |

### Screenshots
Six 2880×1800 screenshots per language (editor, Markdown preview, find,
CSV grid, split editor, log viewer), taken from a real store-flavour
build with the interface in that language:

    TEXT3_CARGO_FEATURES=store sh scripts/macos-bundle.sh release
    python3 scripts/screenshots/shoot.py --mas --all-locales   # about 20 minutes
    python3 scripts/screenshots/shoot.py --mas --locale de-DE  # one language

Needs a Retina screen of at least 1440×900 points and the Screen Recording
and Accessibility permissions for the terminal; Text³ must stay frontmost
while it runs. Output: `store/mas/<code>/screenshots/<n>-<scene>.png`.
Only `en-US` and `fi` are kept in the repository (about 5 MB per language,
so all 26 would add 130 MB); the others are ignored by git and made again
before an upload. App Store Connect shows the primary language's
screenshots for a localization that has none. The sample documents are
English in every language; only the interface is translated, and spell
check uses English in every language so the samples are not underlined
(#429). Each image is flattened to opaque sRGB RGB without an alpha
channel (`scripts/screenshots/flatten.swift`; the window's transparent
rounded corners take its edge colour), and `check_metadata.py` checks
every screenshot's size (1280×800, 1440×900, 2560×1600 or 2880×1800),
that it is an 8-bit still PNG without an alpha channel, and that a
language has at most ten (#430). All 26 languages were retaken this way
on 2026-12-03 from one store build of main 4a9d1a1 (MacBook Pro, macOS
27.2, 5K display, #442); the 24 not kept here are in the local
`store/mas/<code>/screenshots/` folders of the checkout that took them,
so take them again on another machine or after a visible UI change.

### App Store Connect answers
- **Category:** primary Developer Tools, secondary Productivity.
- **Price:** 0 € (D69). The two in-app purchases: "Support purchase"
  below.
- **App Privacy:** "Data Not Collected". The store build makes no network
  connections of its own (no network entitlement, no update check; Apple's
  store service handles the support purchase), has no account,
  analytics, advertising or crash reporting service; settings, recovery
  files and local history stay in the app's container on the Mac.
- **Age rating:** every content question "None" or "No": no violence,
  sexual content, profanity, drugs, gambling, horror or medical content;
  no user-generated content, messaging or chat; no unrestricted web
  access (links in Markdown open in the user's browser, and only on
  request); no advertising, contests or parental controls. Expected
  result: 4+.
- **Encryption:** `ITSAppUsesNonExemptEncryption = false` (Info.plist).
- **Copyright:** © 2026 Text³ contributors.
- **URLs** (all answered 200 on 2026-11-28):
  - Support: https://github.com/Zanttux/text3/issues
  - Marketing: https://text3.app/ (own domain since #913; before that
    https://zanttux.github.io/text3/, which redirects)
  - Privacy policy: https://github.com/Zanttux/text3/blob/main/PRIVACY.md
- **Notes for Review:** no account or sign-in is needed. Open any text
  file with File › Open; View › Markdown Source and Preview and View ›
  Structured View show the main views. The app is open source
  (MPL-2.0); the same features are in the free download. The optional
  support purchase is under Help › Support Text³… (also a link in About):
  two consumable purchases that unlock nothing and can be repeated.

### Entering the listing (manual)
Screenshots can be uploaded with `scripts/store/screenshots.py mas`
(docs/RELEASE.md, "Store screenshots"); the texts are still entered by hand.
Pushing the texts and screenshots from CI is not set up: it needs an App
Store version in "Prepare for Submission" and a tool (fastlane `deliver`
or the App Store Connect API) on the runner, and the privacy and age
answers have no API anyway. Until then, for each version:
1. App Store Connect › Text³ › the macOS version › each language
   (add the 25 localizations once): paste the six texts from
   `store/mas/<code>/` and upload the screenshots.
2. Or locally, with fastlane installed and the API key from
   `~/.config/text3-signing`: `fastlane deliver --metadata_path store/mas
   --skip_binary_upload --skip_screenshots` (screenshots need the
   `screenshots/<code>/` layout of fastlane, so upload them by hand).
   Not tried yet.

## Support purchase (#1262, D69)
The store build offers two consumable in-app purchases that unlock
nothing. Code: `text3-platform/src/store/` (`macos.rs` makes the calls,
`transaction.rs` decides what a transaction means).

| Product ID | Name in the store | About |
|---|---|---|
| `io.github.zanttux.text3.support.small` | Small support purchase | 4.99 EUR |
| `io.github.zanttux.text3.support.large` | Large support purchase | 19.99 EUR |

- **Where:** Help › Support Text³… (also the command palette and a link in
  About). Prices are asked for when the window opens.
- **Transactions:** the app observes the payment queue from its first frame
  on, so a purchase left unfinished or approved later is finished then.
  Purchased and failed ones are finished as they are reported; one still
  being bought or waiting for approval is not. Unknown product IDs are
  finished and ignored.
- **Network:** while the app observes the queue, StoreKit may synchronise it
  with Apple and ask the person to sign in (the header of
  `addTransactionObserver:`), so the store build may contact Apple at any
  start, through the system's service (PRIVACY.md).
- **Lost thanks:** a transaction is finished before the window is told. If
  Text³ quits before the window shows the thanks (also one approved while it
  was closed and quit unopened), the thanks is not shown again. The purchase
  itself stands.
- **Errors:** a failed transaction or price request writes its error domain
  and code to stderr (`text3: store error SKErrorDomain 2`), nothing else.
- **What App Review sees** if the store does not return both products (not
  created yet, or not available to the reviewer): the window says "Could not
  reach the store." with Try again and no amounts. So create both products
  and submit them with the version.
- **No receipt validation:** nothing is unlocked, so there is nothing to
  protect; no receipt is read or sent.
- **Purchases started on the App Store page:** not supported. Do not
  promote these purchases in App Store Connect: the app does not implement
  `paymentQueue:shouldAddStorePayment:forProduct:`, which would open a
  payment sheet at start-up with no window asking for it.
- **StoreKit 1:** the original API (`SKProductsRequest`, `SKPaymentQueue`),
  because StoreKit 2 is Swift only and would add a Swift build step. Apple
  [deprecated it](https://developer.apple.com/documentation/storekit/choosing-a-storekit-api-for-in-app-purchases)
  (SDK: macOS 15) and points to it for apps that run on macOS 11 or
  earlier, as Text³ does (`LSMinimumSystemVersion` 11.0); an Apple engineer wrote that no removal date exists and one would
  be [announced in advance](https://developer.apple.com/forums/thread/851655)
  (both checked 2027-01-01). Risk: Apple may remove it or App Review may
  object; then `store/macos.rs` needs a Swift shim.
- **Network entitlement:** not added. No Apple documentation was found that
  says StoreKit needs `com.apple.security.network.client`; the traffic is a
  system service's, and one
  [third-party test](https://github.com/chaninlaw/Mewt/issues/8) (StoreKit 2)
  bought without it. **Not verified here.** In the signed build: if the
  products are "Ready to Submit", the Mac is online and the window still
  says it could not reach the store, run the app from Terminal for its
  error line and look in Console for
  `deny network-outbound` from `text3`; only then add the entitlement (and
  update PRIVACY.md).

### Owner steps in App Store Connect
1. Text³ › In-App Purchases: create both as **Consumable** with the IDs
   above, set the price and the name and description in each language,
   and add a screenshot of the Support window for review.
2. The first in-app purchases are submitted together with an app version.
   `scripts/store/mas-submit.py` does not add them: choose them on the
   version's page.

### Trying it (sandbox)
Upload a build and install it with **TestFlight**: its purchases go to
Apple's sandbox and cost nothing. A sandbox tester account (Users and
Access › Sandbox) is for a development-signed build with a development
profile; the Apple Distribution build cannot be started locally. Check:
both prices in the Mac's currency; buy each, twice; cancel the sheet; Ask
to Buy (approve after quitting, then start again); purchases turned off in
Screen Time; no network. Run
`/Applications/Text³.app/Contents/MacOS/text3` from Terminal to read stderr,
and write down the domain and code that a closed sheet gives: anything but
`SKErrorDomain 2` would show as "The purchase did not go through."

**Not run:** no product exists yet, and nothing was bought or asked from
Apple. The tests use made-up queue, transaction and product objects;
`SKPaymentQueue addPayment:`, the real request and the sheet are untried.

## Uploading a build
### Private API rejection (#849)

Apple rejected 0.2.5 build 728 on 2026-12-21 for the unused winit import
`_CGSSetWindowBackgroundBlurRadius`. D53 removes the private blur calls in
the separately vendored dependency. `scripts/package-mas.sh` now runs
`scripts/check-mas-api.py` against the bundled executable before embedding
the provisioning profile or signing for distribution, also when
`TEXT3_NO_BUILD` uses a prebuilt executable. Both `nm -u` and `strings -a`
must succeed and contain neither private blur symbol. This guard catches
the known regression; it is not an exhaustive private-API certification.

Headless verification, without signing credentials or launching the app:

```sh
TEXT3_CARGO_FEATURES=store TEXT3_SIGN_IDENTITY= sh scripts/macos-bundle.sh release
python3 scripts/check-mas-api.py 'target/release/Text³.app/Contents/MacOS/text3'
python3 -m unittest discover -s scripts -p test_check_mas_api.py
```

Before resubmitting, the owner/PM must choose an unused `TEXT3_MAS_BUILD`
above 728 (CI uses its increasing run number), sign and upload the new
package, then submit it for review. The local fix does not upload a build
or change the public version. Review all undefined imports with `nm -u`
against the public SDK framework/library exports when dependencies change;
do not infer Apple approval from the known-symbol guard alone.

### Signing and upload

The `package (Mac App Store)` job in `.github/workflows/package.yml` runs
in the `signing` environment, never for pull requests or pushes to main:
- **Push a `v*` tag:** it builds and signs the package with
  `scripts/package-mas.sh` and uploads it to App Store Connect
  (`xcrun altool --upload-app` with the API key). The build then appears
  in App Store Connect › Text³ › TestFlight/builds after Apple processes
  it; an owner-authorized local submission uses the helper below.
- **Dry run:** Actions › Package › Run workflow (on `main`). Same build
  and signature, then `xcrun altool --validate-app` instead of the upload:
  Apple checks the package, nothing is stored.

The build number (`CFBundleVersion`) is the workflow run number, so every
upload is new and higher. Secrets used: `MAS_APP_CERT_P12`,
`MAS_INSTALLER_CERT_P12`, `MAS_PROVISIONING_PROFILE`, `APPLE_TEAM_ID`,
`APPLE_API_KEY_P8`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER`, and
`MACOS_CERT_PASSWORD`, which is assumed to be the password of both store
`.p12` files too (the import fails at once if it is not). They live in a
temporary keychain and `$RUNNER_TEMP` files removed at the end of the job.
The package is not kept as an artifact.

Not verified yet: the real upload and validation run only on GitHub; the
first `v*` tag (or a dry run) is the first test.

## Secrets
Keys and certificates live only in `~/.config/text3-signing` on the
owner's machine and in the GitHub environment `signing`
(docs/SECURITY_SECRETS.md). Nothing secret is in the repository.


## Submitting for review (#847)

`scripts/store/mas-submit.py` is an operator tool for the owner, using
Python 3.9+ and `/usr/bin/openssl` on macOS (no pip packages). It does not
upload builds, create store versions, change listing metadata, or publish
an approved app. Run it only from reviewed, trusted code, never from a
pull request checkout with access to signing material. No workflow or CI
credentials are changed by this helper.

### Owner provisions a separate submission key

The existing **Developer** API key is for notarization and build uploads;
it cannot submit for review. In App Store Connect → Users and Access →
Integrations, the owner creates a **team API key with App Manager access**
(Admin also works, but is broader than needed). Creating/downloading this
key and granting app access are owner-only steps. Keep the existing
Developer key unchanged. Do not paste either key into chat, issues, logs,
or the repository, and do not give this key to CI.

Inside `~/.config/text3-signing` (owner-owned, mode 700), the owner places
the downloaded `.p8` file and creates `mas-api-key.json` (both mode 600).
The JSON fields are `key_id` (the ten-character key ID), `issuer_id`
(the team issuer UUID), and `private_key` (only the `.p8` filename in that
same directory). Use the actual values locally; no populated example is
kept here. Symlinks and path traversal in the filename are refused.
`--credentials-dir` can select another private directory for this same
layout. The helper does not source shell files or search for other keys.

It signs a ten-minute ES256 JWT with OpenSSL; the private key is passed
through stdin and the token stays in memory. Credentials, review contact
values, response bodies and OpenSSL diagnostics are never printed. API
requests are HTTPS-only to Apple's fixed API host; redirects are refused.
Each response is limited to 4 MiB, each collection to 100 pages, and a run
to 1,000 requests/eight minutes (an in-flight socket operation has a
30-second timeout). There are no automatic write retries.

### Check, then submit after owner authorization

The requested version must already exist in App Store Connect and must
exactly match the uploaded build's marketing version. For example:

```sh
python3 scripts/store/mas-submit.py --version 0.2.5 --dry-run
```

This is an **authenticated, read-only** check, not an offline simulation.
It only sends GET requests. It finds Text³ by its store bundle ID, selects
the matching macOS version, then the newest uploaded `VALID`, unexpired,
App Store eligible build in the matching macOS prerelease version. It
never substitutes a build from a different marketing version: the old
prepared `1.0` version and uploaded `0.2.4` build mentioned in STATUS need
to be reconciled in App Store Connect or by a new upload first.

The checklist checks the primary locale's HTTPS privacy-policy URL, a
current manual price entry, at least one enabled territory, all four
review-contact fields, and a complete Mac screenshot set in the primary
locale. It follows pagination, including screenshots and submission items.
These are presence/readiness checks: the owner still verifies the
4.99 EUR tier and intended territories, privacy declarations, age rating,
agreements, accurate metadata, and the suitability of the actual build
and screenshots. Apple performs the final submission validation. A failed
check exits nonzero and makes no changes. The URL is not fetched, and
contact values are not displayed.

After the dry run and the owner's authorization to submit:

```sh
python3 scripts/store/mas-submit.py --version 0.2.5 --submit
```

The helper sets `releaseType` to `MANUAL`, attaches the selected build,
creates a `reviewSubmissions` resource, adds the version through
`reviewSubmissionItems`, and patches the submission with `submitted=true`.
It rechecks the item list, attached build and manual release setting before
the final write. **Approval does not publish the app**: the owner releases
it in App Store Connect on launch day.

A stopped run may have completed some writes. Run `--dry-run` again and
inspect App Store Connect before retrying. The helper reuses one empty
macOS draft or one containing only this version. A version already in
review, unrelated items, multiple drafts, unresolved issues or an existing
item with a different build/release setting stops the run instead of
creating duplicates or submitting other work. It does not cancel reviews
or delete drafts. Avoid concurrent edits/submissions: Apple has no atomic
transaction covering these separate requests. Authentication/role errors
explain the required owner action without exposing Apple's response body.

### Checks and protocol provenance

```sh
python3 -m unittest discover -s scripts -p 'test_mas_submit.py'
```

Tests use original synthetic API fixtures and a disposable generated P-256
key, verifying the JWT signature with OpenSSL. They require no account,
real signing material, network requests or desktop access. Live submission
and real-account readiness remain unverified until the owner runs the tool.

Implementation written for Text³ from Apple's official documentation,
checked 2026-12-21 (no external source code or fixtures):

- [API token requirements](https://developer.apple.com/documentation/appstoreconnectapi/generating-tokens-for-api-requests),
  and RFC 7518 §3.4 for the JWT ES256 signature representation.
- [Prerelease versions](https://developer.apple.com/documentation/appstoreconnectapi/get-v1-prereleaseversions)
  and [builds](https://developer.apple.com/documentation/appstoreconnectapi/get-v1-builds).
- [Review submissions](https://developer.apple.com/documentation/appstoreconnectapi/review-submissions)
  and [submission items](https://developer.apple.com/documentation/appstoreconnectapi/review-submission-items).
- [Manual prices](https://developer.apple.com/documentation/appstoreconnectapi/get-v1-apppriceschedules-_id_-manualprices)
  and [territory availability](https://developer.apple.com/documentation/appstoreconnectapi/get-v2-appavailabilities-_id_-territoryavailabilities).
- [Submission permissions and owner steps](https://developer.apple.com/help/app-store-connect/manage-submissions-to-app-review/submit-an-app/).
