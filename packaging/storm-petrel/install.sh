#!/bin/sh
# Checks that Storm Petrel can run here, then adds it to the applications
# menu and the desktop.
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

# Writes the menu entry for a copy of the game in folder $1.
entry() {
  cat <<ENTRY
[Desktop Entry]
Type=Application
Name=Storm Petrel
Exec="$1/storm-petrel" --fullscreen
Icon=$1/storm-petrel.png
Terminal=false
Categories=Game;
ENTRY
}

# The desktop asks before running any icon except a shortcut to the applications menu.
# Everyone who uses this computer shares that menu, so the game it starts goes where only
# the administrator can change it.
home=/opt/storm-petrel
menu=/usr/local/share/applications
as_admin=sudo
[ "$(id -u)" != 0 ] || as_admin=

install_for_everyone() {
  $as_admin rm -rf "$home" &&
    $as_admin mkdir -p "$home" "$menu" &&
    $as_admin cp -r "$DIR/storm-petrel" "$DIR/storm-petrel.png" "$DIR/VERSION" "$DIR/assets" "$home/" &&
    $as_admin chown -R root:root "$home" &&
    $as_admin chmod -R u=rwX,go=rX "$home" &&
    entry "$home" | $as_admin tee "$menu/storm-petrel.desktop" > /dev/null &&
    $as_admin chmod 644 "$menu/storm-petrel.desktop"
}

desktop="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
[ -n "$desktop" ] || desktop="$HOME/Desktop"
mkdir -p "$desktop"
icon="$desktop/storm-petrel.desktop"

echo "Adding Storm Petrel to the applications menu. This may ask for your password."
if install_for_everyone; then
  cat > "$icon" <<LINK
[Desktop Entry]
Type=Link
Name=Storm Petrel
Icon=$home/storm-petrel.png
URL=$menu/storm-petrel.desktop
LINK
  echo "This folder and the download are no longer needed."
else
  echo "That did not work, so the desktop will ask each time before it starts the game," >&2
  echo "and this folder must stay where it is." >&2
  home="$DIR"
  entry "$home" > "$icon"
fi
chmod 644 "$icon"

echo "Installed $(cat "$DIR/VERSION"). Open Storm Petrel from the desktop, or run:"
echo "  \"$home/storm-petrel\" --fullscreen"
