#!/bin/bash
# Writes the Homebrew cask for a Mac package made by packaging/mac.sh.
#   packaging/cask.sh ZIP > 2d-games.rb
set -euo pipefail

zip="$1"
here="$(cd "$(dirname "$0")" && pwd)"
if ! [[ "$(basename "$zip")" =~ ^2d-games-([0-9]+\.[0-9]+\.[0-9]+)-mac\.zip$ ]]; then
    echo "No cask: $zip is not a Mac package" >&2
    exit 1
fi
version="${BASH_REMATCH[1]}"
checksum="$(shasum -a 256 "$zip" | cut -d ' ' -f 1)"

cat <<CASK
cask "2d-games" do
  version "$version"
  sha256 "$checksum"

  url "https://github.com/jo95017/2Dgames/releases/download/mac-#{version}/2d-games-#{version}-mac.zip"
  name "2D Games"
  desc "Collection of retro-style games for children and grown-ups"
  homepage "https://github.com/jo95017/2Dgames"

  livecheck do
    url "https://github.com/jo95017/2Dgames.git"
    regex(/^mac-(\d+(?:\.\d+)+)$/i)
    strategy :git
  end

  depends_on arch: :arm64
  depends_on :macos

  suite "2D Games"

  zap trash: [
CASK
for title in "$here"/*/title; do
    echo "    \"~/Library/Application Support/$(basename "$(dirname "$title")")\","
done
printf '  ]\nend\n'
