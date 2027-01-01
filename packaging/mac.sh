#!/bin/bash
# Makes the Mac package of the games from their built programs: one folder, with an app for
# each game. Without names it takes every game.
#   packaging/mac.sh VERSION [GAME]...
#
# The apps are signed "ad hoc", which only says that they are whole. Before anyone else can open
# them without a warning, they have to be signed with a Developer ID and notarised by Apple.
set -euo pipefail
cd "$(dirname "$0")/.."

FOLDER="2D Games"

fail() {
    echo "Not packaged: $*" >&2
    exit 1
}

version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "'$version' is not a version such as 1.0.0"
shift

if [ $# -eq 0 ]; then
    for title in packaging/*/title; do
        set -- "$@" "$(basename "$(dirname "$title")")"
    done
fi
for game; do
    [[ "$game" =~ ^[a-z0-9-]+$ ]] || fail "'$game' is not a game's name"
    [ -f "packaging/$game/title" ] || fail "there is no game called $game"
    [ -x "target/release/$game" ] || fail "$game is not built: cargo build --release --bins"
done

package=package/mac
rm -rf "$package"
mkdir -p "$package/$FOLDER"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 packaging/notices.py aarch64-apple-darwin > "$work/LIBRARIES.txt"

# The picture of game $1 in the sizes that the Finder asks for. The drawing is 256 dots wide,
# so there is nothing larger to give it.
icon() {
    local set="$work/$1.iconset"
    mkdir "$set"
    for size in 16 32 128; do
        sips -z $size $size "packaging/$1/$1.png" --out "$set/icon_${size}x$size.png" > /dev/null
        sips -z $((size * 2)) $((size * 2)) "packaging/$1/$1.png" \
            --out "$set/icon_${size}x$size@2x.png" > /dev/null
    done
    cp "packaging/$1/$1.png" "$set/icon_256x256.png"
    iconutil --convert icns --output "$2" "$set"
}

for game; do
    title="$(cat "packaging/$game/title")"
    app="$package/$FOLDER/$title.app"
    resources="$app/Contents/Resources"
    mkdir -p "$app/Contents/MacOS" "$resources/assets"

    cp "target/release/$game" "$app/Contents/MacOS/"
    cp -R "assets/$game" "$resources/assets/"
    cp LICENSE "$work/LIBRARIES.txt" "$resources/"
    echo "$title $version for Mac" > "$resources/VERSION"
    icon "$game" "$resources/$game.icns"

    minimum="$(vtool -show-build "$app/Contents/MacOS/$game" | awk '$1 == "minos" { print $2; exit }')"
    cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en_GB</string>
    <key>CFBundleExecutable</key><string>$game</string>
    <key>CFBundleIconFile</key><string>$game</string>
    <key>CFBundleIdentifier</key><string>io.github.jo95017.$game</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>$title</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.games</string>
    <key>LSMinimumSystemVersion</key><string>$minimum</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
    plutil -lint -s "$app/Contents/Info.plist"

    # The hardened runtime is what Apple asks of a notarised app.
    codesign --force --options runtime --sign - "$app"
    codesign --verify --deep --strict "$app"
done

zip="package/2d-games-$version-mac.zip"
rm -f "$zip"
ditto -c -k --keepParent "$package/$FOLDER" "$zip"
echo "$zip"
