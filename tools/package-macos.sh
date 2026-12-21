#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
for arch in aarch64 x86_64; do
    cargo build --locked --release --target "$arch-apple-darwin"
done

version=$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json, sys; print(json.load(sys.stdin)["packages"][0]["version"])')
app=target/RustyEgg.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp assets/rustyegg.icns "$app/Contents/Resources/"
lipo -create target/{aarch64,x86_64}-apple-darwin/release/rustyegg -output "$app/Contents/MacOS/RustyEgg"
lipo "$app/Contents/MacOS/RustyEgg" -verify_arch arm64 x86_64
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>RustyEgg</string>
    <key>CFBundleIconFile</key><string>rustyegg.icns</string>
    <key>CFBundleIdentifier</key><string>org.rustyegg.game</string>
    <key>CFBundleName</key><string>RustyEgg</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" target/RustyEgg-macOS.zip
