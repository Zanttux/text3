# Releases and versioning

## Versioning
Semantic Versioning, starting at `0.0.1`. The single source of truth is
`[workspace.package] version` in `Cargo.toml`; all crates inherit it.

- `0.0.x`: pre-alpha development builds. Anything may change.
- `0.y.0`: bump the minor version at milestone exits (M1 → 0.1.0, …).
- Patch releases for fixes within a milestone.
- `1.0.0` only after M7 gates: all P0 acceptance tests, no known data-loss
  or security blockers, verified artifacts and owner approval.

Tag format `vX.Y.Z`. CHANGELOG.md, tag and manifest versions must match.

The website's Download section and hero button link the newest published
`vX.Y.Z` release (a non-draft release with files, pre-releases included),
read when the site is built (`website/build.py`). Release-candidate tags
such as `v0.3.0-rc1`, and `nightly`, never move the site.

Release steps:
1. Collate the changelog fragments in their own pull request before
   tagging: `python3 scripts/collate-changes.py --write` moves every
   `changelog.d` fragment into CHANGELOG.md `## [Unreleased]` and
   docs/STATUS.md (`--dry-run` lists them first); then rename
   `## [Unreleased]` to `## [x.y.z] — date` there and put a new, empty
   `## [Unreleased]` above it (the collate script and its tests need it).
   Everyone in `git log --format=%an vLAST..main` who is not a maintainer
   or a bot is in CONTRIBUTORS.md and thanked in the entry.
2. Cargo.toml version and the CHANGELOG.md `## [x.y.z]` section match the
   tag, and the version with its date is the first `<release>` in
   `packaging/linux/io.github.zanttux.text3.metainfo.xml`
   (`scripts/test_metainfo.py` checks both).
3. Push the `vX.Y.Z` tag; the Package workflow publishes the pre-release.
4. Update the README status line: the version and its release link.
5. The Website workflow rebuilds the site by itself after the tag's
   Package run succeeds. If that run fails (for example only the Mac App
   Store job) but the release was published, run the Website workflow by
   hand (Actions › Website › Run workflow) so the site links it.

## Release cadence

Owner visibility decision, 2026-12-09: publish a pre-release every Friday
when main has user-visible changes and CI is green. If either condition
is missing, wait until both are met. Versions so far: v0.2.5 on 2026-12-14, v0.2.6 on 2026-12-21 and
v0.2.7 on 2026-12-28 (a Monday: it carries the security fixes of #995); each Friday's
release is subject to those checks.

This cadence is for versioned pre-releases; the automatic nightly builds
continue under D23. Follow the release steps above for each version.

## Distribution
Built natively in CI (#379): Windows x64 and Arm64, macOS Apple Silicon and
Intel (separate signed, notarized downloads), Linux x64 and Arm64. Only the
x64, Apple Silicon and Windows 11 targets have been tried by hand.
Advertise only tested targets. Windows installer and portable build; macOS
signed and notarized bundle; Linux archive or AppImage first. Verify signing
costs, store requirements and licenses before committing to a channel.

Binary releases must ship a third-party licence notices file (BSD-2-Clause,
BSD-3-Clause and MIT dependencies require it); generate it in CI (e.g. cargo-about).

Generate it with `scripts/third-party-notices.py THIRD_PARTY_NOTICES.md`
(crates linked into the app, all platforms, with their license texts;
MIT notices generated from crate authors where the package omits the
file; Apache-2.0 and BSL-1.0 texts from other packages where a crate
names the license but omits its file). Each different license text is
written once, at the end, with the components it applies to (#310). CI runs it on
every pull request and fails if any crate lacks license text. License,
advisory and source policy: `deny.toml`, checked by cargo-deny in CI.

Packaging: `scripts/package.py` builds, for the current platform, an
unsigned installer (Windows: per-user Inno Setup `-setup.exe`, no admin
rights, optional Open With registration; macOS: `.dmg`; Linux: `.deb`)
and a portable archive (`-portable`, with a `text3-portable` marker that
keeps settings and data in a `data` folder next to the program) in
`target/dist/` (macOS: `Text³.app` in a zip;
Windows: zip; Linux: tar.xz) with LICENSE, README, CHANGELOG, the
third-party notices and a `.sha256` file. The `Package` workflow runs it
on Linux, Windows and macOS for `v*` tags and on manual dispatch, and
keeps the archives as workflow artifacts for 14 days. Since 2026-11-26
(D23) it also runs on every push to main and publishes them: a `publish`
job (the only one with `contents: write`, pushes only) replaces the
`nightly` pre-release, or creates a pre-release for a `v*` tag, with the
archives and `SHA256SUMS`. A push to main during a build does not cancel it:
that build is published and the newest waiting commit is built next, and a
rerun of an older commit leaves a newer nightly in place (#1101). The new
nightly is uploaded as a draft (`nightly-next`) and its tag moved before the
old one is deleted, so a refused release leaves the old one (#1222). Since 2026-11-28 (D28, #174) pushes also run a `package (macOS, signed, aarch64|x86_64)`
job in the `signing` environment (main and `v*` tags only). A separate
job without signing access builds each native macOS executable and passes it
as a workflow artifact to the signing job; the signing job does not compile.
It applies the Developer ID signature with the hardened runtime and a secure
timestamp, notarization of the DMG and of the portable app (`xcrun notarytool`,
App Store Connect API key), stapled tickets, and a Gatekeeper check; its files replace the
unsigned macOS ones in the release. Locally: `TEXT3_SIGN_IDENTITY`
(certificate SHA-1 or name), `TEXT3_NOTARY_KEY`, `TEXT3_NOTARY_KEY_ID`,
`TEXT3_NOTARY_ISSUER` for scripts/package.py; secrets policy in
docs/SECURITY_SECRETS.md. Each package build also writes a CycloneDX
1.5 SBOM per platform (`scripts/sbom.py`: linked crates for that target
with version, license, Package URL and Cargo.lock checksum), and the
release notes are the matching CHANGELOG.md section
(`scripts/release-notes.py`: `## [x.y.z]` for a `v*` tag, Unreleased for
nightly; a tag without its section fails the release). Still missing for
a stable release: Windows signing (SignPath Foundation declined on
2026-12-03; reapply after the launch, #174, #366). A `v*` tag also uploads the Mac
App Store package to App Store Connect (`package (Mac App Store)` job,
docs/APP_STORE.md); a manual run of the workflow only validates it.
Its `store` executable is likewise built in a separate job without signing
access, then downloaded by the package job.

CI builds releases from tagged commits with the lockfile and produces
checksums, SBOM, notices and release notes. The owner approves publishing.
All nightly and tagged release downloads, including Linux and Windows,
carry a GitHub/Sigstore build attestation. Verify with
`gh attestation verify <file> -R Zanttux/text3`.
The push-only `publish` job attests every release asset after assembling
`SHA256SUMS` and before uploading; only that job has `id-token: write`
and `attestations: write` (owner approval 2026-12-08, #781).
Updates: Text³ can check GitHub for a newer release, or with the Nightly
builds channel for a newer `nightly` (manual, or once a day if the user
opts in; D38) and links to the release page. It never
downloads or installs anything itself. Automatic installation waits for
signed releases, a signed update manifest, rollback and a threat model;
those need signing keys and owner approval (docs/AUTONOMY.md).

CLI: `text3 [FILE…]`, `text3 --diff LEFT RIGHT`, `--version`, `--help`,
`--register`/`--unregister` (file manager Open With, per user)
(`--` ends options). Proposed: `--new`; `--tail` later. No shell interpolation of paths. Importing Notepad++
settings requires consent and never modifies the originals.

## Flathub (#782): not now
Checked on 2026-12-30 (docs.flathub.org, "Requirements"). Two rules stand in
the way:

- A Flathub manifest must not contain AI-generated or AI-assisted content,
  and disclosing it does not help. AI tools must not open the submission or
  write its texts either. Claude and Codex therefore write no manifest here.
- New applications must be stable releases; Text³ is a pre-alpha.

After a stable release a person could write and submit the manifest by hand,
and would have to disclose how the application itself is made; the reviewers
decide. What a packager needs to know: build with `--features store` (no
update check); GTK 3 for printing; file access `host`, and `host-os:ro` for
the system's spelling dictionaries. Move to Trash uses the user's own trash.

## winget (#377)

`packaging/windows/winget/` holds the manifest for `Zanttux.Text3`. It is
not submitted yet: sending it to `microsoft/winget-pkgs` is part of the
launch (#366). For each release change the version in the three files, the
address and the SHA-256 of the installer, then check them with
`winget validate --manifest packaging\windows\winget`.

Tested 2026-12-27 with 0.2.6 on Windows 11 on Arm (build 26300, winget
1.30), with a standard and an administrator token:

- `/SP- /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` (what winget passes)
  installs for the user in both cases, writes nothing under HKLM and does
  not start the app.
- `winget uninstall --silent` removes the program folder, the Start menu
  entry, "Open with" and the uninstall entry.
- `winget install --manifest` from a local file stops at the SmartScreen
  window, because the installer is not signed (#174) and a local manifest
  is not a trusted source. By winget's source code (`InstallerTrusted`),
  packages from the official source are marked as trusted; whether its
  review accepts an unsigned installer shows only when it is sent.

## Microsoft Store (MSIX)
Microsoft Store build, free with an optional support purchase (D69, below;
#79); every feature stays in the free downloads too. The Mac App Store build is in docs/APP_STORE.md.

What the package is:
- `scripts/make-msix.py` builds the release with the `store` feature (no
  update check, no default-app offer, no `--register`), lays out
  `text3.exe`, the bundled fonts, licences and third-party notices, the
  logos from `packaging/windows/msix/Assets` (`scripts/make-icons.py
  --msix`) and `packaging/windows/msix/AppxManifest.xml`, indexes the logos
  with `makepri` and packs an **unsigned** `.msix` with `makeappx`
  (Windows SDK). The Store signs it on submission.
- Full-trust desktop app (`runFullTrust`), Windows 10 1809 or later, x64
  and arm64 (one package per architecture; CI job "package (MSIX, …)").
- File types: the five groups of `text3_app::defaults` (read from that
  file, so the lists stay the same) as `windows.fileTypeAssociation`
  entries. Windows then offers Text³ in Open with; users pick defaults in
  Settings › Apps › Default apps. An execution alias gives `text3 FILE` in
  terminals.
- Settings and recovery live in the package's
  `%LOCALAPPDATA%\Packages\<family>\LocalState` (`settings::package_root`),
  not under `%APPDATA%`: Windows would redirect those writes into a hidden
  per-package copy that Explorer does not show. Uninstalling removes them.
- No file sandbox otherwise: Save, Save As and Export as PDF write where
  the user chooses, as the unpackaged build does (#687). One exception:
  new files Text³ creates under `%APPDATA%` or `%LOCALAPPDATA%` (outside
  `LocalState`) are redirected into the package's private copy, but
  only for Text³; the print spooler, which writes Export as PDF's
  partial file on Windows, runs outside the package and writes to the
  real folder. An export into such a folder is untested; it may fail
  (the old file stays) and leave a hidden `.text3-partial` file there,
  or succeed if Windows merges the real and private views. Saving is
  not affected beyond the redirection itself. Documents rarely live
  there.

What only the owner can supply (Partner Center account, annual fee):
1. Reserve the app name in Partner Center (Apps and games › New product ›
   MSIX or PWA app) and set the price: free (D69, which replaces the
   4.99 € of D40; the change to 0 € was submitted to certification on
   2027-01-01 and is not confirmed live).
2. From Product management › Product identity, copy **Package/Identity/Name**,
   **Package/Identity/Publisher** (`CN=…`) and
   **Package/Properties/PublisherDisplayName**, and store them as repository
   variables `TEXT3_MSIX_IDENTITY_NAME`, `TEXT3_MSIX_PUBLISHER` and
   `TEXT3_MSIX_PUBLISHER_DISPLAY_NAME` (not secrets: they are public in the
   package). Without them the packages carry placeholder values and the
   Store rejects them.
3. Run the Package workflow (or take the artifacts `text3-msix-x64` and
   `text3-msix-arm64` from a main build) and upload both `.msix` files in a
   submission, with the listing, age rating and the `runFullTrust`
   justification ("desktop text editor: opens and saves the files the user
   chooses").

Local test install (developers): on Windows with the Windows SDK,
`python scripts/make-msix.py --test-sign` signs the package with a
throwaway self-signed certificate for the placeholder publisher and writes
the public `.cer` next to it. Trust it once (elevated:
`Import-Certificate -FilePath <cer> -CertStoreLocation
Cert:\LocalMachine\TrustedPeople`), then `Add-AppxPackage <msix>`; remove
both afterwards. Never ship a test-signed package.

### Support purchase in the Microsoft Store (#1262, D69)
The store build offers two add-ons that unlock nothing, under Help ›
Support Text³… (also the command palette and a link in About). Code:
`text3-platform/src/store/windows.rs` makes the calls
(Windows.Services.Store), `addons.rs` decides what the answers mean.

| Product ID (`InAppOfferToken`) | Name in the store | About |
|---|---|---|
| `text3.support.small` | Small support purchase | 4.99 EUR |
| `text3.support.large` | Large support purchase | 19.99 EUR |

**Developer-managed consumables**, not Store-managed. A Store-managed one
would fit a purchase that unlocks nothing better (it can be bought again
without any report), but the [submission API](https://learn.microsoft.com/en-us/windows/uwp/monetize/create-and-manage-submissions-using-windows-store-services)
"cannot be used with apps or add-ons that use mandatory app updates and
Store-managed consumable add-ons" and answers 409, which would end the
automatic updates below (checked 2027-01-01). A developer-managed one
[cannot be bought again](https://learn.microsoft.com/en-us/windows/uwp/monetize/enable-consumable-add-on-purchases)
until the app reports it fulfilled (quantity 1), so:

- After a purchase succeeds the window thanks for it and the app reports it
  fulfilled.
- A report that did not get through (connection lost, app closed) is made
  when the window next asks for the prices: the app asks for the person's
  unfinished add-ons and reports them, without a dialog or a charge.
- A purchase the store answers with "already purchased" is reported and then
  thanked for, without a charge.
- Nothing is asked of the store before the window opens: not at start-up.
- Outside a Store package (the exe built with `--features store` and run
  directly) the window says "Could not reach the store."
- A failed call writes its error code to stderr (`text3: store error
  0x803f6107`), nothing else. The purchase window does not work when Text³
  runs as administrator (Microsoft's limit).

**To create in Partner Center** (owner; the add-ons do not exist yet):
1. Apps and games › Text³ › Pricing and availability: base price **Free**
   (submitted to certification on 2027-01-01; check that it is live).
2. Apps and games › Text³ › Add-ons › **Create a new add-on**. Product type
   **Developer-managed consumable**, product ID `text3.support.small`. The
   type and the product ID cannot be changed afterwards. Do **not** choose
   Store-managed consumable: the submission API would stop working.
3. Start the submission. Pricing and availability: markets as the app, base
   price the tier at 4.99 EUR. Properties: content type as offered for a
   support purchase (Electronic software download fits), no subscription.
   Store listing (at least English): title "Small support purchase",
   description "Supports the development of Text³. It unlocks nothing."
   Submit to the Store.
4. The same for `text3.support.large`: "Large support purchase", the tier at
   19.99 EUR.
5. Publish the app version that has the purchase (the packages must be
   certified and installed from the Store before add-ons answer). The app
   finds the add-ons by their product IDs; their Store IDs are not in the
   code.
6. Test with the Store install: both prices show; buy, cancel, buy the same
   amount twice; disconnect the network and open the window.

Not tried with the Microsoft Store: whether certification accepts an add-on
that unlocks nothing, and what the purchase dialog answers on cancel (the
code takes "not purchased" with no error, or with a cancel code, as
cancelled; any other error shows "The purchase did not go through.").

### Automatic Microsoft Store updates (#417)
Submissions run one at a time (concurrency group `microsoft-store-submission`); if several tags queue behind a running one, GitHub keeps only the newest pending run, which is fine because a later version supersedes the skipped one.

After the first manual submission, the Package workflow submits both MSIX
architectures on `v*` tag pushes in `Zanttux/text3`. The dedicated
`submit-msstore` job waits for both builds, downloads only that run's
artifacts, and uses the protected `signing` environment. It does not run
on pull requests, main pushes or manual workflow runs, and does not block
the GitHub downloads. Store submissions are serialized across tags and
tag reruns do not cancel an active submission.

The owner supplies `TEXT3_MS_TENANT_ID` (directory GUID), `TEXT3_MS_CLIENT_ID` and
`TEXT3_MS_CLIENT_SECRET` as environment secrets (never repository files).
The Entra application must be associated with the Partner Center account
and authorized to submit updates. Local credential availability does not
configure GitHub: the owner must also provision these environment secrets.
The existing MSIX identity variables above must contain the real Store
identity. The script defaults to Text³'s Store ID `9PN9HLX007P7`.

`scripts/store/ms-submit.py` checks the packages before creating a draft,
keeps the existing submission's listings and other metadata, replaces the
packages through a ZIP upload, commits, then polls until Store ingestion
accepts the commit. Certification and publication continue asynchronously;
a successful job does not mean the version is certified or live.
The tag version must match both packages. Existing pending submissions
and versions that do not advance the published version are rejected;
the script never deletes a submission to make room for a rerun.

If a tag's upload fails after it created a draft, the log names the draft
and the reason the API gave. Fix the cause on main, then run Actions ›
Store submission (retry) on main with the tag and the draft's number: it
takes the MSIX files the tag's own Package run built and finishes that
draft. Leave the number empty when no draft is pending. Give only a number
that a failed run printed: the draft's packages are replaced and it is
sent. A draft that already lists the new packages (the upload or the commit
failed) is refused; delete it in Partner Center and leave the number empty.

**The price and updates by hand (#1053).** An update through the API
replaces the whole submission, price included. While the price was set to
4.99 € in Partner Center the API returned it as `Base` and refused `Base`
when sent back, and leaving it out would silently have made the app free. So
the script stops before it creates a draft (exit code 3) when it cannot send
the price back, and the tag's job shows a warning instead of failing. The
price change to **Free** (D69) was made by hand in Partner Center and
submitted to certification on 2027-01-01; it is not confirmed live. If the
API then returns `Free`, which the script accepts, the tag's upload works by
itself again (not tried yet). If it still returns `Base`, updates stay
manual: in Partner Center, Text³ › Start update › Packages, remove the old
packages, add the tag's two MSIX files (artifacts `text3-msix-x64` and
`text3-msix-arm64`), leave Pricing and availability alone and submit
([msstore-cli #195](https://github.com/microsoft/msstore-cli/issues/195)).

Publication is automatic after certification (TEAM.md, owner 2026-12-22).
For a launch hold, set the `signing` environment variable
`TEXT3_MS_HOLD_PUBLISH` to `true` **before** tagging; the local equivalent
is `--hold-publish`. This sends the submission to certification with a
manual publication hold. Clearing the variable affects future submissions,
not an already-held submission.

For an authorized local release with credentials already exported by the
owner, pass the two MSIX paths and `--expected-version X.Y.Z` to the script.
Do not enable shell tracing. Do not edit an API-created draft in Partner
Center: it can no longer be committed through the API. On an interrupted
run, use the printed submission ID with `--poll-only SUBMISSION_ID` to
inspect progress without creating, changing or committing anything. A
polling timeout is an incomplete check, not proof of failure. The default
poll limit is 60 attempts, ten seconds apart, with a 120-second request
timeout. An uncommitted draft or a failed submission
needs operator investigation before a new upload; there is no automatic
deletion or blind retry of a mutation.

The implementation and synthetic regression fixtures were written for
Text³ by Codex from Microsoft's [submission API specification](https://learn.microsoft.com/en-us/windows/uwp/monetize/manage-app-submissions)
and [Azure Blob upload specification](https://learn.microsoft.com/en-us/rest/api/storageservices/put-blob),
without copying sample or library code. Offline tests:
`python3 -m unittest discover -s scripts -p 'test_ms_submit.py'`.
These tests do not establish live Partner Center permissions or certification.

## Store screenshots (#875)

`scripts/store/screenshots.py` is an operator tool (Python standard
library) that replaces the store screenshot sets with the local files.
Take or copy the images first (docs/APP_STORE.md, docs/TESTING.md), run
the dry run, read the list, then upload:

```sh
python3 scripts/store/screenshots.py mas --dry-run
python3 scripts/store/screenshots.py mas --upload
python3 scripts/store/screenshots.py msstore --dry-run
python3 scripts/store/screenshots.py msstore --upload [--hold-publish]
```

A dry run sends GET requests only (Microsoft still needs a token request).
It is not an offline simulation.

**Mac App Store.** Reads `store/mas/<code>/screenshots/*.png` for all 26
App Store locale codes, in file name order, and needs the submission key
described in docs/APP_STORE.md (`~/.config/text3-signing`,
`--credentials-dir`). It takes the one editable macOS version (`--version`
narrows it), and replaces the desktop set of every locale that has local
files. Locales without local files are listed and left unchanged: only
en-US and fi are committed, so take the other 24 first. A set whose file
names and checksums already match is skipped. A missing App Store
localization stops the run before any write; add it in App Store Connect.
Old screenshots are deleted after Apple has processed the new ones, except
those removed first to stay within ten per set. It does not submit for
review. After a stopped run, run the dry run and then the upload again.

**Microsoft Store.** The listing texts are `store/msstore/<language>/*.txt` in all 26 languages (`features.txt`, `search_terms.txt`, `captions.txt` (one per screenshot, in order) and `trailer.txt` (the lines shown in the trailer; how it is made: docs/TESTING.md, “Trailer”) hold one entry per line); the art shared by all languages is in `store/msstore/art/`; `scripts/store/check_metadata.py` checks them against the Partner Center limits in CI. Reads `store/msstore/<language>/screenshots/*.png`
(today en-US) and needs the `TEXT3_MS_*` variables above. The language
listing must already exist. It creates a submission, replaces only the
`Screenshot` images (packages, texts and other images are kept) and
**commits it**, so it goes to certification and, without `--hold-publish`,
publishes. Unlike the Mac App Store, identical sets are not skipped: every
`--upload` run submits again. Captions are carried over by position (the
n-th new image gets the n-th old caption), so check them in Partner Center
after adding, removing or reordering images. A pending submission is left
untouched. Do not run it while a release tag's Store job is waiting or
running.

Keys stay in `~/.config/text3-signing` and the GitHub `signing`
environment (docs/SECURITY_SECRETS.md) and are never printed. No workflow
runs this tool. Neither upload has been run against a real account yet.
Tests use synthetic API responses:
`python3 -m unittest discover -s scripts -p 'test_store_screenshots.py'`.
Written for Text³ from Apple's
[asset upload](https://developer.apple.com/documentation/appstoreconnectapi/uploading-assets-to-app-store-connect)
and Microsoft's submission API documentation; no sample code.

## Windows signing through SignPath Foundation (owner steps, #174)
Status 2026-12-03: the owner applied; SignPath declined (project too new,
too little public history and visibility). Reapply with the same steps
after the launch (#366).
The application is made in the owner's name, so only the owner can send
it. Prepared: docs/CODE_SIGNING_POLICY.md (the policy page SignPath
Foundation asks for: what is signed, team roles, privacy).
1. Apply at https://signpath.org/apply as an open-source project:
   repository https://github.com/Zanttux/text3, licence MPL-2.0, policy page
   https://github.com/Zanttux/text3/blob/main/docs/CODE_SIGNING_POLICY.md,
   build system GitHub Actions (`.github/workflows/package.yml`).
2. After acceptance, SignPath sets up the organization and project. Add to
   the GitHub environment `signing`: secret `SIGNPATH_API_TOKEN`; variables
   `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`,
   `SIGNPATH_POLICY_SLUG`.
3. Allow SignPath's action for this repository: Settings › Actions ›
   General › "Allow … select actions", add
   `SignPath/github-action-submit-signing-request@*`. The repository allows
   only GitHub's own actions, and GitHub refuses to start a workflow that
   names any other action, even in a skipped job (2026-11-30: #288 stopped
   the package workflow this way and was reverted).
4. Claude then adds the signing job again (the reverted #288: SignPath's official action
   `SignPath/github-action-submit-signing-request` v2, pinned to commit
   c92b958760219087e01f8d67a1669ed57afe2627), tests it on a manual run and
   adds SignPath's attribution line to CODE_SIGNING_POLICY.md.
