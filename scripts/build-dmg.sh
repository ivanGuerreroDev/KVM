#!/usr/bin/env bash
# Builds dist/Sidehop-VERSION.dmg, for Apple Silicon and Intel.
#
# By default the signature is ad hoc, so macOS asks the user to confirm the first launch. To avoid that, set
# SIDEHOP_SIGN_IDENTITY to a "Developer ID Application" certificate, and SIDEHOP_NOTARY_PROFILE to a profile that
# `xcrun notarytool store-credentials` saved.
set -euo pipefail

cd "$(dirname "$0")/.."
source scripts/swift-env.sh

export MACOSX_DEPLOYMENT_TARGET=14.0
readonly IDENTITY="${SIDEHOP_SIGN_IDENTITY:--}"
readonly BUILD=dist/build
readonly APP=$BUILD/dmg/Sidehop.app
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
readonly DMG="dist/Sidehop-$version.dmg"

for target in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target list --installed | grep -qx "$target" ||
        { echo "Run this first: rustup target add $target" >&2; exit 1; }
done

rm -rf "$BUILD" "$DMG"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Helpers" "$APP/Contents/Resources"

echo "Building the engine..."
cargo build --quiet --release --locked -p sidehop --target aarch64-apple-darwin --target x86_64-apple-darwin
lipo -create target/{aarch64,x86_64}-apple-darwin/release/sidehop -output "$APP/Contents/Helpers/sidehop-engine"

echo "Building the app..."
slices=()
for arch in arm64 x86_64; do
    options=(--package-path ui --configuration release --product SidehopApp --triple "$arch-apple-macosx14.0")
    swift build "${options[@]}" >"$BUILD/swift-$arch.log" 2>&1 || { cat "$BUILD/swift-$arch.log" >&2; exit 1; }
    cp "$(swift build "${options[@]}" --show-bin-path)/SidehopApp" "$BUILD/Sidehop-$arch"
    slices+=("$BUILD/Sidehop-$arch")
done
lipo -create "${slices[@]}" -output "$APP/Contents/MacOS/Sidehop"
strip -x "$APP/Contents/MacOS/Sidehop" "$APP/Contents/Helpers/sidehop-engine"

swiftc -o "$BUILD/make-icon" scripts/make-icon.swift
"$BUILD/make-icon" site/logo.svg "$BUILD/AppIcon.iconset"
iconutil --convert icns "$BUILD/AppIcon.iconset" --output "$APP/Contents/Resources/AppIcon.icns"
sed "s/>VERSION</>$version</" ui/Info.plist >"$APP/Contents/Info.plist"
cp LICENSE "$APP/Contents/Resources/"

echo "Signing..."
sign=(codesign --force --options runtime --sign "$IDENTITY")
[[ "$IDENTITY" == - ]] || sign+=(--timestamp)
"${sign[@]}" --identifier io.github.ivanguerrerodev.sidehop.engine "$APP/Contents/Helpers/sidehop-engine"
"${sign[@]}" "$APP"
codesign --verify --deep --strict "$APP"

echo "Packing..."
ln -s /Applications "$BUILD/dmg/Aplicaciones"
cp scripts/installer-readme.txt "$BUILD/dmg/Léeme.txt"
hdiutil create -quiet -volname Sidehop -srcfolder "$BUILD/dmg" -fs HFS+ -format UDZO "$DMG"
if [[ "$IDENTITY" != - ]]; then
    codesign --sign "$IDENTITY" --timestamp "$DMG"
    if [[ -n "${SIDEHOP_NOTARY_PROFILE:-}" ]]; then
        xcrun notarytool submit "$DMG" --keychain-profile "$SIDEHOP_NOTARY_PROFILE" --wait
        xcrun stapler staple "$DMG"
    fi
fi
echo "$DMG"
