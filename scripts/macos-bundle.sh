#!/bin/sh
# Build Text³.app (unsigned) into target/<profile>/Text³.app.
# Usage: scripts/macos-bundle.sh [release|debug] [--open [file]]
set -eu
cd "$(dirname "$0")/.."
profile=${1:-release}
# TEXT3_CARGO_FEATURES=store builds the Mac App Store flavour (#79).
features=${TEXT3_CARGO_FEATURES:+--features $TEXT3_CARGO_FEATURES}
# Fail fast with a clear message when cargo is missing (#439), before
# anything in target/ is touched, so an old bundle is never mistaken for
# a new one.
if [ -z "${TEXT3_NO_BUILD:-}" ] && ! command -v cargo >/dev/null 2>&1; then
  echo "macos-bundle.sh: cargo not found on PATH; install Rust (https://rustup.rs) or add ~/.cargo/bin to PATH" >&2
  exit 127
fi
# TEXT3_NO_BUILD=1 bundles the binary already in target/: the signing jobs
# build in an earlier step, so no build script or proc macro of a
# dependency runs while the signing keys are on the machine (#174).
if [ -n "${TEXT3_NO_BUILD:-}" ]; then :
elif [ "$profile" = release ]; then cargo build --release --locked -p text3-app $features; else cargo build --locked -p text3-app $features; fi
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app="target/$profile/Text³.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "target/$profile/text3" "$app/Contents/MacOS/text3"
# Icons (docs/BRAND.md): Assets.car holds the icon (CFBundleIconName Text3,
# compiled from packaging/macos/Text3.icon by scripts/make-icons.py): the
# layered icon on macOS 26 and its flattened images on earlier systems;
# text3.icns (CFBundleIconFile) is the fallback.
cp packaging/icons/text3.icns packaging/icons/text3-document.icns packaging/macos/Assets.car "$app/Contents/Resources/"
# Bundled editor fonts with their licences (#176), loaded only when chosen.
rm -rf "$app/Contents/Resources/fonts"
cp -R assets/fonts "$app/Contents/Resources/fonts"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
# Localized Info.plist strings (#540): for each language the bundle
# declares, the local-network purpose string from locales/<code>/main.ftl.
codes=$(sed -n 's/.*<key>CFBundleLocalizations<\/key><array>\(.*\)<\/array>.*/\1/p' packaging/macos/Info.plist | sed 's/<\/string><string>/ /g; s/<string>//; s/<\/string>//')
for code in $codes; do
  dir="locales/$(echo "$code" | tr _ -)"
  [ -d "$dir" ] || dir=$(ls -d "locales/$code"-* 2>/dev/null | head -1)
  text=$(sed -n 's/^macos-local-network-usage = //p' "$dir/main.ftl" | sed 's/\\/\\\\/g; s/"/\\"/g')
  if [ -z "$text" ]; then echo "macos-bundle.sh: no macos-local-network-usage for $code" >&2; exit 1; fi
  mkdir -p "$app/Contents/Resources/$code.lproj"
  printf '"NSLocalNetworkUsageDescription" = "%s";\n' "$text" > "$app/Contents/Resources/$code.lproj/InfoPlist.strings"
  plutil -lint -s "$app/Contents/Resources/$code.lproj/InfoPlist.strings"
done
# Seal the whole bundle with an ad-hoc signature. The linker signs only the
# executable; a downloaded (quarantined) bundle whose signature does not
# cover Info.plist and Resources is reported as "damaged" by Gatekeeper
# and cannot be opened at all (#166). With a sealed ad-hoc signature macOS
# instead offers Privacy & Security › Open Anyway for the unsigned app.
# With TEXT3_SIGN_IDENTITY (a Developer ID Application identity in the
# keychain; set only by the signed release job, #174) the bundle is signed
# for real with the hardened runtime and a secure timestamp instead.
if [ -n "${TEXT3_SIGN_IDENTITY:-}" ]; then
  codesign --force --options runtime --timestamp --sign "$TEXT3_SIGN_IDENTITY" "$app"
else
  codesign --force --sign - --timestamp=none "$app"
fi
codesign --verify --strict "$app"
echo "$app"
if [ "${2:-}" = --open ]; then
  shift 2
  open -n "$app" --args "$@"
fi
