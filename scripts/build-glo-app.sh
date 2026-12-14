#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
. "$root/scripts/macos-signing.sh"

case "${1:---release}" in
  --debug) profile=debug ;;
  --release) profile=release ;;
  *) echo "Usage: $0 [--debug|--release]" >&2; exit 2 ;;
esac

export CARGO_TARGET_DIR="$root/target"
export HEX_LOCAL_BUILD=1 MACOSX_DEPLOYMENT_TARGET=15.0
export SCRAWL_HELPER_PLIST="$root/packaging/macos/scrawl-helper-Info.plist"
if [ "$profile" = release ]; then
  cargo build --locked --release --bin hex >&2
else
  cargo build --locked --bin hex >&2
fi

version=$(hex_version "$root")
build_number=$(hex_build_number "$version")
output="$CARGO_TARGET_DIR/app"
mkdir -p "$output"
staging=$(mktemp -d "$output/staging-glo.XXXXXX")
trap 'rm -rf "$staging"' EXIT
bundle="$staging/Glo.app"
contents="$bundle/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources" "$staging/icons"

cp "$CARGO_TARGET_DIR/$profile/hex" "$contents/MacOS/glo"
cp "$CARGO_TARGET_DIR/$profile/scrawl-helper" "$contents/MacOS/scrawl-helper"
cp "$root/app/Info.plist" "$contents/Info.plist"
cp "$root/LICENSE" "$root/THIRD_PARTY_NOTICES.md" "$contents/Resources/"
plutil -replace CFBundleShortVersionString -string "$version" "$contents/Info.plist"
plutil -replace CFBundleVersion -string "$build_number" "$contents/Info.plist"
plutil -insert NSCameraUsageDescription -string "Glo mirrors and records a cabled iPhone's screen for a capture." "$contents/Info.plist"

xcrun actool "$root/app/AppIcon.icon" \
  --compile "$staging/icons" --platform macosx --minimum-deployment-target 15.0 \
  --app-icon AppIcon --standalone-icon-behavior all \
  --output-partial-info-plist "$staging/icons.plist" --warnings --notices >&2
cp "$staging/icons/AppIcon.icns" "$staging/icons/Assets.car" "$contents/Resources/"

codesign --force --sign - --identifier io.github.titofebus.glo.scrawl-helper "$contents/MacOS/scrawl-helper"
codesign --force --sign - --entitlements "$root/.github/release/hex.entitlements" "$bundle"
codesign --verify --deep --strict "$bundle"

destination="$output/Glo.app"
if [ -e "$destination" ] || [ -L "$destination" ]; then
  if [ -L "$destination" ] || [ "$(plutil -extract CFBundleIdentifier raw -o - "$destination/Contents/Info.plist")" != io.github.titofebus.glo ]; then
    echo "Refusing to replace an unrelated app at $destination" >&2
    exit 1
  fi
  rm -rf "$destination"
fi
mv "$bundle" "$destination"
printf '%s\n' "$destination"
