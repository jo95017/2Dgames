#!/bin/sh
# Installs the newest release of every game on a Raspberry Pi 5, downloading only those that
# are new or have a newer version. Run it again to update them. Give it names, such as
# clean-plate, to look at only those.
#
# The icons go in a folder on the desktop called games. It also puts an icon on the desktop
# itself, Update Games, which downloads this script and runs it.
set -eu

ALL="storm-petrel word-rocket clean-plate brick-bounce gem-drop playground-tag moon-guard castle-cannon legion-bridge river-hop robot-orders tile-palace moon-cheese creature-detective museum-night-1 museum-night-2 museum-night-3 stamp-mystery fairy-lights tea-tray-derby snail-trail picnic-chess"
RELEASES=https://github.com/jo95017/2Dgames/releases
TAGS="https://github.com/jo95017/2Dgames.git/info/refs?service=git-upload-pack"
SOURCE=https://raw.githubusercontent.com/jo95017/2Dgames/main/packaging

if [ "$(uname -s)-$(uname -m)" != "Linux-aarch64" ]; then
  echo "These games are for 64-bit Raspberry Pi OS. This is $(uname -s) $(uname -m)." >&2
  exit 1
fi

[ $# -gt 0 ] || set -- $ALL
for game; do
  case " $ALL " in
    *" $game "*) ;;
    *) echo "There is no game called $game. Choose from: $ALL" >&2; exit 1 ;;
  esac
done

# In the home folder, because a game that cannot go in /opt has to stay where it is unpacked.
work="$(mktemp -d "$HOME/2dgames-XXXXXX")"
cd "$work"
installed="" current="" waiting="" failed=""

# Git's own list of the tags, because GitHub's list of releases can be asked for only 60 times
# an hour by everyone who shares an internet connection.
if ! wget -q -O versions "$TAGS" || ! grep -a -q refs/tags/ versions; then
  echo "The newest versions could not be looked up. Check the internet connection, then run this again." >&2
  rm -f versions
  cd "$HOME"
  rmdir "$work"
  exit 1
fi

# The newest version of game $1, such as v0.1.2, or nothing if it has none.
newest() {
  grep -a -o "refs/tags/$1-v[0-9][0-9.]*" versions | sed 's/.*-v/v/' | sort -V | tail -n 1
}

desktop="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
[ -n "$desktop" ] || desktop="$HOME/Desktop"
icons="$desktop/games"
if ! mkdir -p "$icons"; then
  echo "The folder $icons could not be made, so nothing was installed." >&2
  rm -f versions
  cd "$HOME"
  rmdir "$work"
  exit 1
fi

# Moves the icon of game $1 off the desktop into the folder, or makes it if there is none.
# $2 is what the game's VERSION file says, such as Clean Plate v0.1.2.
file_icon() {
  if [ -e "$desktop/$1.desktop" ]; then
    mv -f "$desktop/$1.desktop" "$icons/"
  elif [ ! -e "$icons/$1.desktop" ]; then
    cat > "$icons/$1.desktop" <<LINK
[Desktop Entry]
Type=Link
Name=${2% v*}
Icon=/opt/$1/$1.png
URL=/usr/local/share/applications/$1.desktop
LINK
  fi || echo "The icon of $1 could not be put in $icons." >&2
}

for game; do
  echo
  echo "== $game"
  version="$(newest "$game")"
  if [ -z "$version" ]; then
    echo "Not released yet."
    waiting="$waiting $game"
    continue
  fi
  have="$(cat "/opt/$game/VERSION" 2>/dev/null || true)"
  if [ "${have##* }" = "$version" ]; then
    echo "Already up to date: $version."
    file_icon "$game" "$have"
    current="$current $game"
    continue
  fi

  package="$game-pi5.tar.gz"
  # Storm Petrel has the repository's one "latest" release. The rest have one each.
  case "$game" in
    storm-petrel) link="$RELEASES/latest/download/$package" ;;
    *) link="$RELEASES/download/$game/$package" ;;
  esac

  got=0
  wget -q -O "$package" "$link" || got=$?
  # wget says 8 when the server answers that there is no such file.
  if [ "$got" = 8 ]; then
    echo "Not released yet."
    waiting="$waiting $game"
  elif [ "$got" = 0 ] && tar xf "$package" && "./$game/install.sh"; then
    file_icon "$game" "$(cat "$game/VERSION")"
    installed="$installed $game"
    if cmp -s "$game/VERSION" "/opt/$game/VERSION"; then
      rm -r "./$game"
    fi
  else
    echo "$game could not be installed." >&2
    failed="$failed $game"
  fi
  rm -f "$package"
done

# What the icon runs. A terminal shows it, because it may ask for a password.
updater() {
  cat <<UPDATER
#!/bin/sh
# Downloads the newest installer of the games and runs it, for the Update Games icon.
update() {
  folder="\$(mktemp -d)" || return 1
  trap 'rm -rf "\$folder"' EXIT
  wget -q -O "\$folder/install-all.sh" $SOURCE/install-all.sh && sh "\$folder/install-all.sh"
}

echo "Updating the games."
if update; then
  echo "The games are up to date."
else
  echo "Something went wrong. Check the internet connection, then try again."
fi
printf "Press Enter to close this window. "
read -r _
exit
UPDATER
}

# As in install.sh: the desktop asks before running any icon except a shortcut to the
# applications menu, which everyone shares, so only the administrator can change what it runs.
add_updater() {
  place=/opt/2dgames-update
  menu=/usr/local/share/applications
  as_admin=sudo
  [ "$(id -u)" != 0 ] || as_admin=

  wget -q -O update.png "$SOURCE/update.png" &&
    updater > update.sh &&
    cat > update.desktop <<ENTRY &&
[Desktop Entry]
Type=Application
Name=Update Games
Exec=x-terminal-emulator -e $place/update.sh
Icon=$place/update.png
Terminal=false
Categories=Game;
ENTRY
    # "install" makes new files, so the updater that may be running now is not cut short.
    $as_admin install -d "$place" "$menu" &&
    $as_admin install -m 755 update.sh "$place/update.sh" &&
    $as_admin install -m 644 update.png "$place/update.png" &&
    $as_admin install -m 644 update.desktop "$menu/2dgames-update.desktop" || return 1

  cat > "$desktop/2dgames-update.desktop" <<LINK
[Desktop Entry]
Type=Link
Name=Update Games
Icon=$place/update.png
URL=$menu/2dgames-update.desktop
LINK
}

echo
echo "== Update Games icon"
if add_updater; then
  echo "To update every game, open Update Games on the desktop."
else
  echo "The Update Games icon could not be added. To update, run this again." >&2
fi
rm -f versions update.sh update.png update.desktop

cd "$HOME"
echo
[ -z "$installed" ] || echo "Installed:$installed"
[ -z "$current" ] || echo "Already up to date:$current"
[ -z "$waiting" ] || echo "Not released yet:$waiting"
rmdir "$work" 2>/dev/null || echo "Keep the folder $work, which still holds something."
if [ -n "$failed" ]; then
  echo "Failed:$failed. Check the internet connection, then run this again." >&2
  exit 1
fi
