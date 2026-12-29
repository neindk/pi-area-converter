#!/usr/bin/env bash
# Build the release binary and package it as a macOS .app bundle and .zip.
#
# Usage:
#   scripts/bundle-macos.sh               # build for the current architecture
#   scripts/bundle-macos.sh --universal   # build a universal (arm64 + x86_64) binary
#   scripts/bundle-macos.sh --dmg         # also create a .dmg disk image
set -euo pipefail

cd "$(dirname "$0")/.."

APP_NAME="PI Area Converter"
BIN_NAME="pi-area-converter"
BUNDLE_ID="com.pi.area-converter"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"

UNIVERSAL=0
MAKE_DMG=0
for arg in "$@"; do
    case "$arg" in
        --universal) UNIVERSAL=1 ;;
        --dmg) MAKE_DMG=1 ;;
        -h|--help)
            sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
    esac
done

if [[ "$UNIVERSAL" == 1 ]]; then
    TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)
    ARCH="universal"
else
    case "$(uname -m)" in
        arm64) TARGET="aarch64-apple-darwin" ;;
        x86_64) TARGET="x86_64-apple-darwin" ;;
        *)
            echo "Unsupported architecture: $(uname -m)" >&2
            exit 1
            ;;
    esac
    TARGETS=("$TARGET")
    ARCH="$(uname -m)"
fi

for target in "${TARGETS[@]}"; do
    echo "Building $BIN_NAME for $target (release)..."
    cargo build --release --target "$target"
done

BINARY_DIR="target/${TARGETS[0]}/release"
if [[ "${#TARGETS[@]}" -gt 1 ]]; then
    BINARY="$(mktemp -t pi-area-converter)"
    lipo -create \
        "target/${TARGETS[0]}/release/$BIN_NAME" \
        "target/${TARGETS[1]}/release/$BIN_NAME" \
        -output "$BINARY"
else
    BINARY="$BINARY_DIR/$BIN_NAME"
fi

DIST_DIR="dist"
APP_DIR="$DIST_DIR/$APP_NAME.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BINARY" "$APP_DIR/Contents/MacOS/$BIN_NAME"
chmod +x "$APP_DIR/Contents/MacOS/$BIN_NAME"
cp assets/icon.icns "$APP_DIR/Contents/Resources/icon.icns"

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>icon.icns</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.utilities</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
</dict>
</plist>
EOF

# Ad-hoc signature: enough for local distribution and required on Apple Silicon.
codesign --force --deep --sign - "$APP_DIR" >/dev/null

ZIP_PATH="$DIST_DIR/PI-Area-Converter-${VERSION}-macOS-${ARCH}.zip"
rm -f "$ZIP_PATH"
ditto -c -k --sequesterRsrc --keepParent "$APP_DIR" "$ZIP_PATH"

echo "Created $APP_DIR"
echo "Created $ZIP_PATH"

if [[ "$MAKE_DMG" == 1 ]]; then
    DMG_PATH="$DIST_DIR/PI-Area-Converter-${VERSION}-macOS-${ARCH}.dmg"
    STAGING="$(mktemp -d)"
    cp -R "$APP_DIR" "$STAGING/"
    ln -s /Applications "$STAGING/Applications"
    rm -f "$DMG_PATH"
    hdiutil create -volname "$APP_NAME" -srcfolder "$STAGING" -ov -format UDZO "$DMG_PATH" >/dev/null
    rm -rf "$STAGING"
    echo "Created $DMG_PATH"
fi
