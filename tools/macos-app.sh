#!/bin/bash
# Builds the macOS app, for Apple's and Intel's processors in one, zipped:
#
#   tools/macos-app.sh VERSION OUT
#
# It is signed for this machine only ("ad hoc"), not by a developer Apple
# knows, so macOS asks before the first start (README.md says how).
set -euo pipefail
version=${1:?usage: $0 VERSION OUT}
out=$(mkdir -p "${2:?usage: $0 VERSION OUT}" && cd "$2" && pwd)
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
targets="aarch64-apple-darwin x86_64-apple-darwin"
# shellcheck disable=SC2086
rustup target add $targets
for t in $targets; do cargo build --release --locked --target "$t"; done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/Paritas Installer.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/paritas-installer" \
  target/{aarch64,x86_64}-apple-darwin/release/paritas-installer
icons=$work/icon.iconset
# How Apple marks the icons for sharp screens.
double=@2x
mkdir "$icons"
for s in 16 32 128 256 512; do
  # There is a simpler drawing for the smallest.
  from=assets/icon.png
  if [ $s -le 32 ]; then from=assets/icon-32.png; fi
  sips -z $s $s $from --out "$icons/icon_${s}x$s.png" > /dev/null
  sips -z $((s * 2)) $((s * 2)) assets/icon.png --out "$icons/icon_${s}x$s$double.png" > /dev/null
done
iconutil -c icns -o "$app/Contents/Resources/icon.icns" "$icons"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Paritas Installer</string>
<key>CFBundleIdentifier</key><string>io.github.paritasstorage.installer</string>
<key>CFBundleExecutable</key><string>paritas-installer</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSRemovableVolumesUsageDescription</key><string>To write Paritas OS to the USB drive you choose.</string>
</dict></plist>
PLIST
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$out/Paritas-Installer-$version-macos.zip"
