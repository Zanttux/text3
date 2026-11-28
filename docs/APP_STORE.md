# Mac App Store support build (#79)

Owner request (2026-11-28): a paid "support build" of Text³ in the Mac App
Store, prepared completely. The source stays MPL-2.0 and the free download
keeps every feature (#79); buying from the store is a convenient way to
support the project and get automatic updates.

## What differs from the free download
| | Free download (Developer ID) | Mac App Store |
|---|---|---|
| Bundle id | `io.github.zanttux.sanain` (kept from Sanain: upgrades keep settings) | `io.github.zanttux.text3` (new store app) |
| Build | default features | `--features store` |
| Updates | optional GitHub check (off by default) | the App Store; no update check, no network |
| Sandbox | no | yes: files the user opens (open panel, Finder, drag and drop) |
| Default apps, `--register` | offered | not offered (handled by macOS) |
| Signing | Developer ID + notarization | Apple Distribution + Mac Installer Distribution, App Store review |

The store app and the download are separate apps with separate settings.

## Done (2026-11-28)
- `store` Cargo feature and `text3_app::STORE`: hides the update check
  (menus, palette, Settings, start-up), the default-app offer and shell
  registration; CLI explains instead.
- `packaging/macos/store.entitlements`: app sandbox,
  user-selected read-write files, app-scoped bookmarks. No network.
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

## Still to do
Engineering (Claude):
1. ~~Security-scoped bookmarks for Open Recent, session restore and hot
   exit~~ (done: `text3_app::bookmarks`).
2. ~~Show in Finder through NSWorkspace~~ (done).
3. Find in Folder and Goto Anything on a folder the user chose (folder
   bookmark).
4. ~~CI job for `v*` tags~~ (done: `package (Mac App Store)` in
   `.github/workflows/package.yml`, see "Uploading a build" below).
5. Store listing texts in English and Finnish, screenshots from a real
   build, privacy answers ("Data Not Collected"), age rating.

Owner decisions:
- ~~**Price**~~ decided: 4.99 € (D31), one paid tier, no in-app
  purchases, every feature identical to the free download.
- Submitting for review, once the build and listing are ready.

## Uploading a build
The `package (Mac App Store)` job in `.github/workflows/package.yml` runs
in the `signing` environment, never for pull requests or pushes to main:
- **Push a `v*` tag:** it builds and signs the package with
  `scripts/package-mas.sh` and uploads it to App Store Connect
  (`xcrun altool --upload-app` with the API key). The build then appears
  in App Store Connect › Text³ › TestFlight/builds after Apple processes
  it; choosing it for a version and submitting for review stays manual.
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
