#!/bin/sh
# Installs ASCII Circuit for the current user (no root needed):
#   ~/.local/bin/ascii-circuit
#   ~/.local/share/applications/ascii-circuit.desktop   (application menu entry)
#   ~/.local/share/icons/hicolor/256x256/apps/ascii-circuit.png
# Run again to update. Remove those three files to uninstall.
set -eu
cd "$(dirname "$0")"
BIN="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/256x256/apps"
mkdir -p "$BIN" "$APPS" "$ICONS"
install -m 755 ascii-circuit "$BIN/ascii-circuit"
install -m 644 ascii-circuit.png "$ICONS/ascii-circuit.png"
sed "s|^Exec=.*|Exec=$BIN/ascii-circuit|" ascii-circuit.desktop > "$APPS/ascii-circuit.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true
echo "Installed. Start it from your application menu or run: $BIN/ascii-circuit"
