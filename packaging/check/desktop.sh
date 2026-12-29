#!/bin/bash
# Opens the installed desktop icon with the Raspberry Pi's window manager and file
# manager, on a machine with no monitor, and checks that the game fills the screen.
# Give it the name of a game whose package is installed. Pictures go in shots/.
set -eu

game="$1"
# Linux keeps only 15 letters of a program's name.
name="$(printf %.15s "$game")"

here="$(cd "$(dirname "$0")" && pwd)"
export XDG_RUNTIME_DIR; XDG_RUNTIME_DIR="$(mktemp -d)"
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
mkdir -p shots
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

# Runs a command until it works, for up to 20 seconds.
wait_for() {
  for _ in $(seq 40); do
    if "$@" 2>/dev/null; then return; fi
    sleep 0.5
  done
  echo "FAILED: $*" >&2
  tail -n 20 shots/*.log >&2
  exit 1
}

# Whether the picture near the bottom right corner is lit: the empty desktop is black.
corner_is() {
  grim -t ppm shots/now.ppm
  python3 - "$1" <<'PYTHON'
import sys
data = open("shots/now.ppm", "rb").read()
kind, width, height, _ = data.split(None, 4)[:4]
width, height = int(width), int(height)
start = len(data) - width * height * 3
at = start + ((height - 40) * width + width - 60) * 3
lit = max(data[at:at + 3]) > 40
sys.exit(lit != (sys.argv[1] == "lit"))
PYTHON
}

labwc > shots/labwc.log 2>&1 &
wait_for compgen -G "$XDG_RUNTIME_DIR/wayland-?"  > /dev/null
export WAYLAND_DISPLAY; WAYLAND_DISPLAY="$(basename "$XDG_RUNTIME_DIR"/wayland-?)"
wait_for wlr-randr --output HEADLESS-1 --custom-mode 1920x1080

wayvnc 127.0.0.1 5900 > shots/wayvnc.log 2>&1 &
mkfifo "$XDG_RUNTIME_DIR/keys"
wait_for bash -c 'exec 9<>/dev/tcp/127.0.0.1/5900'
python3 "$here/remote_keys.py" < "$XDG_RUNTIME_DIR/keys" > shots/keys.log 2>&1 &
exec 3> "$XDG_RUNTIME_DIR/keys"
wait_for grep -q connected shots/keys.log

wait_for corner_is dark
dbus-run-session pcmanfm "$HOME/Desktop/$game.desktop" > shots/pcmanfm.log 2>&1 &
sleep 4
grim shots/opened.png
wait_for pgrep -x "$name"
echo "The icon starts the game without asking."
wait_for corner_is lit
echo "It fills the screen."

echo F11 >&3
wait_for corner_is dark
grim shots/window.png
echo F11 >&3
wait_for corner_is lit
echo "F11 leaves full screen and returns to it."
pkill -x "$name"
rm shots/now.ppm
