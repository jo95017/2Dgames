#!/bin/sh
# Makes one archive for each game that has a folder here, from the built programs.
#   packaging/package.sh VERSION [folder of programs]
set -eu
cd "$(dirname "$0")/.."
version="$1"
programs="${2:-target/release}"

rm -rf package
for folder in packaging/*/title; do
  slug="$(basename "$(dirname "$folder")")"
  title="$(cat "$folder")"
  out="package/$slug"

  mkdir -p "$out/assets"
  cp "$programs/$slug" "packaging/$slug/$slug.png" "$out/"
  cp -r "assets/$slug" "$out/assets/"
  sed -e "s/@SLUG@/$slug/g" -e "s/@TITLE@/$title/g" packaging/install.sh > "$out/install.sh"
  chmod +x "$out/install.sh"
  echo "$title $version" > "$out/VERSION"
  tar -C package -czf "package/$slug-pi5.tar.gz" "$slug"
  rm -r "$out"
  echo "package/$slug-pi5.tar.gz"
done
