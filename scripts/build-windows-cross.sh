#!/usr/bin/env bash
# Cross-compile the Windows executable from macOS or Linux using cargo-xwin.
#
# Requirements:
#   rustup target add x86_64-pc-windows-msvc
#   cargo install cargo-xwin
#
# Optional: `llvm-rc` or `windres` on PATH to embed the Windows icon and
# version metadata (e.g. `brew install llvm` on macOS).
#
# Usage:
#   scripts/build-windows-cross.sh
set -euo pipefail

cd "$(dirname "$0")/.."

TARGET="x86_64-pc-windows-msvc"
ARCH="x64"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"

# Homebrew's LLVM is keg-only; add it to PATH if it is installed so that
# llvm-rc can be used for the Windows resources.
if ! command -v llvm-rc >/dev/null 2>&1; then
    for dir in /opt/homebrew/opt/llvm*/bin /usr/local/opt/llvm*/bin; do
        if [[ -x "$dir/llvm-rc" ]]; then
            export PATH="$dir:$PATH"
            break
        fi
    done
fi

cargo xwin build --release --target "$TARGET"

DIST_DIR="dist"
STAGE_DIR="$DIST_DIR/PI Area Converter"
mkdir -p "$STAGE_DIR"
cp "target/$TARGET/release/pi-area-converter.exe" "$STAGE_DIR/PI Area Converter.exe"

ZIP_PATH="$DIST_DIR/PI-Area-Converter-${VERSION}-Windows-${ARCH}.zip"
rm -f "$ZIP_PATH"
(cd "$DIST_DIR" && zip -q -r "$(basename "$ZIP_PATH")" "PI Area Converter")

echo "Created $STAGE_DIR/PI Area Converter.exe"
echo "Created $ZIP_PATH"
