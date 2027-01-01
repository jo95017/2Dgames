#!/bin/sh
# Checks that @TITLE@ can run here, then adds it to the applications menu and the
# desktop. packaging/package.sh fills in the names.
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

missing="$(ldd "$DIR/@SLUG@" | grep 'not found' || true)"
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
Name=@TITLE@
Exec="$1/@SLUG@" --fullscreen
Icon=$1/@SLUG@.png
Terminal=false
Categories=Game;
ENTRY
}

# The desktop asks before running any icon except a shortcut to the applications menu.
# Everyone who uses this computer shares that menu, so the game it starts goes where only
# the administrator can change it.
home=/opt/@SLUG@
menu=/usr/local/share/applications
as_admin=sudo
[ "$(id -u)" != 0 ] || as_admin=

# The new copy takes the old one's place only once it is complete, so an update that fails
# leaves the old game working.
install_for_everyone() {
  $as_admin rm -rf "$home.new" &&
    $as_admin mkdir -p "$home.new" "$menu" &&
    $as_admin cp -r "$DIR/@SLUG@" "$DIR/@SLUG@.png" "$DIR/VERSION" "$DIR/LICENSE" \
      "$DIR/LIBRARIES.txt" "$DIR/assets" "$home.new/" &&
    $as_admin chown -R root:root "$home.new" &&
    $as_admin chmod -R u=rwX,go=rX "$home.new" &&
    entry "$home" | $as_admin tee "$menu/@SLUG@.desktop" > /dev/null &&
    $as_admin chmod 644 "$menu/@SLUG@.desktop" &&
    $as_admin rm -rf "$home" &&
    $as_admin mv "$home.new" "$home"
}

desktop="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
[ -n "$desktop" ] || desktop="$HOME/Desktop"
mkdir -p "$desktop"
icon="$desktop/@SLUG@.desktop"

echo "Adding @TITLE@ to the applications menu. This may ask for your password."
if install_for_everyone; then
  cat > "$icon" <<LINK
[Desktop Entry]
Type=Link
Name=@TITLE@
Icon=$home/@SLUG@.png
URL=$menu/@SLUG@.desktop
LINK
  echo "This folder and the download are no longer needed."
else
  echo "That did not work, so the desktop will ask each time before it starts the game," >&2
  echo "and this folder must stay where it is." >&2
  home="$DIR"
  entry "$home" > "$icon"
fi
chmod 644 "$icon"

echo "Installed $(cat "$DIR/VERSION"). Open @TITLE@ from the desktop, or run:"
echo "  \"$home/@SLUG@\" --fullscreen"
