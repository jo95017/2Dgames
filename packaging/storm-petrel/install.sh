#!/bin/sh
# Checks that Storm Petrel can run here, then puts an icon for it on the desktop.
set -eu

DIR="$(cd "$(dirname "$0")" && pwd)"
case "$DIR" in
  *[\"\`\$\\%]*|*"
"*) echo "Move this folder somewhere with a simpler name, then try again." >&2; exit 1 ;;
esac

if [ "$(uname -s)-$(uname -m)" != "Linux-aarch64" ]; then
  echo "This package is for 64-bit Raspberry Pi OS. This is $(uname -s) $(uname -m)." >&2
  exit 1
fi

missing="$(ldd "$DIR/storm-petrel" | grep 'not found' || true)"
if [ -n "$missing" ]; then
  echo "Some system libraries are missing or too old:" >&2
  echo "$missing" >&2
  echo "Try: sudo apt update && sudo apt full-upgrade" >&2
  exit 1
fi

desktop="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
[ -n "$desktop" ] || desktop="$HOME/Desktop"
mkdir -p "$desktop"
cat > "$desktop/storm-petrel.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=Storm Petrel
Exec="$DIR/storm-petrel" --fullscreen
Icon=$DIR/icon.png
Terminal=false
Categories=Game;
ENTRY
chmod +x "$desktop/storm-petrel.desktop"

echo "Installed. Open Storm Petrel from the desktop, or run:"
echo "  \"$DIR/storm-petrel\" --fullscreen"
