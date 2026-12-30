#!/bin/sh
# Makes the Raspberry Pi package of one game from its built program.
#   packaging/package.sh GAME VERSION
set -eu
cd "$(dirname "$0")/.."
game="$1"
version="$2"
title="$(cat "packaging/$game/title")"

rm -rf package
mkdir -p "package/$game/assets"
cp "target/release/$game" "packaging/$game/$game.png" "package/$game/"
cp LICENSE "package/$game/"
python3 packaging/notices.py > "package/$game/LIBRARIES.txt"
cp -r "assets/$game" "package/$game/assets/"
sed -e "s/@SLUG@/$game/g" -e "s/@TITLE@/$title/g" packaging/install.sh > "package/$game/install.sh"
chmod +x "package/$game/install.sh"
echo "$title $version" > "package/$game/VERSION"
tar -C package -czf "package/$game-pi5.tar.gz" "$game"
rm -r "package/$game"
echo "package/$game-pi5.tar.gz"
