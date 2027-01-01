#!/bin/bash
# Starts every app in a folder, and fails if one of them does not draw a picture.
#   packaging/check/mac.sh FOLDER [PICTURES]
# such as: packaging/check/mac.sh "package/mac/2D Games" shots
# The pictures are kept if a folder is named for them. No window is seen, and nothing is heard.
set -euo pipefail

# Seconds that a game may take.
PATIENCE=60

folder="${1:?give the folder of apps}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
pictures="${2:-$work}"
mkdir -p "$pictures"

count=0
failed=""
for app in "$folder"/*.app; do
    [ -d "$app" ] || continue
    count=$((count + 1))
    name="$(basename "$app" .app)"
    picture="$pictures/$name.png"
    rm -f "$picture"

    program="$(plutil -extract CFBundleExecutable raw "$app/Contents/Info.plist")"
    code=0
    # The Mac has no "timeout". An alarm outlives the change of program, and ends it.
    perl -e 'alarm shift; exec @ARGV or die "$ARGV[0]: $!\n"' "$PATIENCE" \
        "$app/Contents/MacOS/$program" --autopilot --mute --capture "$picture" --at 2 || code=$?

    if [ "$code" != 0 ]; then
        echo "$name stopped with code $code" >&2
        failed="$failed, $name"
    elif [ ! -s "$picture" ]; then
        echo "$name drew no picture" >&2
        failed="$failed, $name"
    fi
done

[ "$count" -gt 0 ] || { echo "There are no apps in $folder" >&2; exit 1; }
[ -z "$failed" ] || { echo "Not working: ${failed#, }" >&2; exit 1; }
echo "All $count games start and draw a picture."
