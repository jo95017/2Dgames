#!/bin/sh
# Downloads the newest release of every game and installs it on a Raspberry Pi 5. Run it
# again to update them. Give it names, such as clean-plate, to install only those.
set -eu

ALL="storm-petrel word-rocket clean-plate brick-bounce gem-drop playground-tag moon-guard"
RELEASES=https://github.com/jo95017/2Dgames/releases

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
installed="" waiting="" failed=""

for game; do
  echo
  echo "== $game"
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

cd "$HOME"
echo
[ -z "$installed" ] || echo "Installed:$installed"
[ -z "$waiting" ] || echo "Not released yet:$waiting"
rmdir "$work" 2>/dev/null || echo "Keep the folder $work, which still holds something."
if [ -n "$failed" ]; then
  echo "Failed:$failed. Check the internet connection, then run this again." >&2
  exit 1
fi
