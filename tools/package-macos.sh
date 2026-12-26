#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
output=target
for arch in aarch64 x86_64; do
    if [[ ${1:-} == --minimal ]]; then
        output=target/minimal
        python3 tools/build_minimal.py --target "$arch-apple-darwin"
    else
        cargo build --locked --release --target "$arch-apple-darwin"
    fi
    wc -c "$output/$arch-apple-darwin/release/rustyegg"
done

version=$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json, sys; print(json.load(sys.stdin)["packages"][0]["version"])')
app=target/RustyEgg.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp assets/rustyegg.icns "$app/Contents/Resources/"
lipo -create "$output"/{aarch64,x86_64}-apple-darwin/release/rustyegg -output "$app/Contents/MacOS/RustyEgg"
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
# Signing resets both slices to 16 KiB alignment. Only Intel needs 4 KiB.
exe="$app/Contents/MacOS/RustyEgg"
lipo -create "$exe" -segalign x86_64 1000 -segalign arm64 4000 -output "$exe.aligned"
mv "$exe.aligned" "$exe"
lipo "$exe" -verify_arch arm64 x86_64
codesign --verify --strict --all-architectures "$app"
ditto -c -k --keepParent "$app" target/RustyEgg-macOS.zip
