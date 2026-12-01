#!/bin/sh
# Builds stand-alone, ready-to-run packages of ASCII Circuit into release/.
#
#   sh packaging/package.sh            # everything this machine can build
#   sh packaging/package.sh mac        # only macOS
#   sh packaging/package.sh windows    # only Windows
#   sh packaging/package.sh linux      # only Linux
#
# macOS   : release/ASCII-Circuit-<version>-macOS-universal.dmg   (ASCII Circuit.app, Apple Silicon + Intel)
# Windows : release/ASCII-Circuit-<version>-Windows-x64.zip       (ascii-circuit.exe)
# Linux   : release/ASCII-Circuit-<version>-Linux-x86_64.tar.gz   (binary, .desktop file, icon)
#           release/ASCII-Circuit-<version>-Linux-arm64.tar.gz
#
# Cross-building from a Mac needs:
#   Windows: the MinGW-w64 linker (brew install mingw-w64)
#   Linux  : zig + cargo-zigbuild (fetched into .tools/ automatically)
set -eu
cd "$(dirname "$0")/.."
ROOT=$(pwd)
export CARGO_INCREMENTAL=0
WHAT=${1:-all}
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)
OUT="$ROOT/release"
STAGE="$ROOT/target/package"
mkdir -p "$OUT"
rm -rf "$STAGE"
mkdir -p "$STAGE"

want() { [ "$WHAT" = all ] || [ "$WHAT" = "$1" ]; }

# Licences shipped in every package: the app (GPL) and the embedded fonts (OFL).
LIC="$STAGE/licenses"
mkdir -p "$LIC"
cp LICENSE "$LIC/LICENSE.txt"
cp assets/fonts/*-OFL.txt "$LIC/"
say() { printf '\n==> %s\n' "$*"; }

# ---------------------------------------------------------------- macOS
if want mac && [ "$(uname)" = Darwin ]; then
  say "macOS (Apple Silicon + Intel)"
  rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null 2>&1 || true
  cargo build --release --locked --target aarch64-apple-darwin
  cargo build --release --locked --target x86_64-apple-darwin
  APP="$STAGE/ASCII Circuit.app"
  mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  lipo -create -output "$APP/Contents/MacOS/ascii-circuit" \
    target/aarch64-apple-darwin/release/ascii-circuit \
    target/x86_64-apple-darwin/release/ascii-circuit
  sed "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
  # Icon: build an .iconset from the 1024 px PNG.
  ICONSET="$STAGE/AppIcon.iconset"
  mkdir -p "$ICONSET"
  for s in 16 32 128 256 512; do
    sips -z $s $s assets/icon/icon-1024.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
    d=$((s * 2))
    sips -z $d $d assets/icon/icon-1024.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
  # Ad-hoc signature so the app starts on Apple Silicon (not notarised; see docs).
  cp -R "$LIC" "$APP/Contents/Resources/licenses"
  codesign --force --deep --sign - "$APP"
  # Disk image with the "drag to Applications" window (layout: packaging/macos/dmg-settings.py).
  DMG="$OUT/ASCII-Circuit-$VERSION-macOS-universal.dmg"
  rm -f "$DMG" "$OUT/ASCII-Circuit-$VERSION-macOS-universal.zip"
  DMGBUILD=$(command -v dmgbuild || true)
  if [ -z "$DMGBUILD" ]; then
    VENV="$ROOT/target/dmg-venv"
    if [ ! -x "$VENV/bin/dmgbuild" ]; then
      echo "Installing dmgbuild into target/dmg-venv …"
      python3 -m venv "$VENV"
      "$VENV/bin/pip" install -q --disable-pip-version-check "dmgbuild==1.6.5"
    fi
    DMGBUILD="$VENV/bin/dmgbuild"
  fi
  "$DMGBUILD" -s packaging/macos/dmg-settings.py \
    -D app="$APP" -D background="$ROOT/packaging/macos/dmg-background.tiff" \
    "ASCII Circuit" "$DMG"
fi

# -------------------------------------------------------------- Windows
if want windows; then
  say "Windows (x64)"
  rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
  cargo build --release --locked --target x86_64-pc-windows-gnu
  W="$STAGE/ASCII-Circuit-$VERSION-Windows-x64"
  mkdir -p "$W"
  cp target/x86_64-pc-windows-gnu/release/ascii-circuit.exe "$W/ASCII Circuit.exe"
  cp packaging/INSTALL.txt "$W/INSTALL.txt"
  cp -R "$LIC" "$W/licenses"
  rm -f "$OUT/ASCII-Circuit-$VERSION-Windows-x64.zip"
  (cd "$STAGE" && zip -q -r "$OUT/ASCII-Circuit-$VERSION-Windows-x64.zip" "$(basename "$W")")
fi

# ---------------------------------------------------------------- Linux
if want linux; then
  ZIG_DIR=$(ls -d "$ROOT"/.tools/zig-dl/zig-* 2>/dev/null | head -1 || true)
  if [ -z "$ZIG_DIR" ] && ! command -v zig >/dev/null 2>&1; then
    echo "zig not found: put it in .tools/zig-dl/ or on the PATH (https://ziglang.org/download/)" >&2
    exit 1
  fi
  [ -n "$ZIG_DIR" ] && PATH="$ZIG_DIR:$PATH"
  PATH="$ROOT/.tools/bin:$PATH"
  export PATH
  command -v cargo-zigbuild >/dev/null 2>&1 || cargo install cargo-zigbuild --locked --root "$ROOT/.tools"
  for pair in "x86_64:x86_64-unknown-linux-gnu" "arm64:aarch64-unknown-linux-gnu"; do
    arch=${pair%%:*}
    triple=${pair#*:}
    say "Linux ($arch)"
    rustup target add "$triple" >/dev/null 2>&1 || true
    # glibc 2.28 or newer: Debian 10+, Ubuntu 18.10+, Fedora 29+, RHEL 8+.
    cargo zigbuild --release --locked --target "$triple.2.28"
    L="$STAGE/ASCII-Circuit-$VERSION-Linux-$arch"
    mkdir -p "$L"
    cp "target/$triple/release/ascii-circuit" "$L/ascii-circuit"
    cp packaging/linux/ascii-circuit.desktop "$L/"
    cp assets/icon/icon-256.png "$L/ascii-circuit.png"
    cp packaging/linux/install.sh "$L/install.sh"
    cp packaging/INSTALL.txt "$L/INSTALL.txt"
    cp -R "$LIC" "$L/licenses"
    chmod +x "$L/ascii-circuit" "$L/install.sh"
    tar -C "$STAGE" -czf "$OUT/ASCII-Circuit-$VERSION-Linux-$arch.tar.gz" "$(basename "$L")"
  done
fi

say "Done:"
ls -lh "$OUT"
