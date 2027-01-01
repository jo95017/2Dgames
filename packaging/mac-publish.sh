#!/bin/bash
# Publishes a signed Mac package on GitHub, and then lists it in the Homebrew tap.
#   packaging/mac-publish.sh ZIP TAP
# TAP is a clone of the tap that can push to it. Needs GH_REPO, and GH_TOKEN or a login.
#
# It can be run again with the same package, and does only what is still to be done. A package
# that is already published is never replaced with another.
set -euo pipefail

fail() {
    echo "Not finished: $*" >&2
    exit 1
}

zip="${1:?give the package}"
tap="${2:?give a clone of the tap}"
name="$(basename "$zip")"
[[ "$name" =~ ^2d-games-([0-9]+\.[0-9]+\.[0-9]+)-mac\.zip$ ]] || fail "$name is not a Mac package"
version="${BASH_REMATCH[1]}"
tag="mac-$version"
cask="$tap/Casks/2d-games.rb"
[ -d "$tap/Casks" ] || fail "$tap is not a Homebrew tap"

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Whatever GitHub has under this tag's name, published or not.
fetch() {
    gh release download "$tag" --pattern "$name" --dir "$1"
}

same() {
    cmp "$zip" "$1/$name" >&2 || fail "GitHub's $name differs from this one, and was left alone. \
Listed versions never change: release the games again with a higher version."
}

if fetch "$work/before" 2> "$work/why"; then
    echo "$name is on GitHub already."
    same "$work/before"
    # An interrupted upload leaves a draft that nobody else can see. This changes nothing if the
    # release is out. Storm Petrel keeps the repository's one "latest" release.
    gh release edit "$tag" --draft=false --latest=false
else
    gh release create "$tag" "$zip" --verify-tag --latest=false --title "2D Games for Mac $version" \
        --notes "Every game, for Macs with Apple silicon. See the README for how to install them." ||
        fail "GitHub did not take the package. Looking for it first said: $(cat "$work/why")"
fi
fetch "$work/after" || fail "$name could not be downloaded again"
same "$work/after"

# Running an old release again must not take everyone back to it.
if [ -f "$cask" ]; then
    listed="$(sed -n 's/^  version "\(.*\)"$/\1/p' "$cask")"
    newest="$(printf '%s\n%s\n' "$listed" "$version" | sort -V | tail -n 1)"
    [ "$newest" = "$version" ] || fail "the tap already lists $listed, which is newer"
fi

"$here/cask.sh" "$work/after/$name" > "$work/cask.rb"
cp "$work/cask.rb" "$cask"
git -C "$tap" add Casks/2d-games.rb
if git -C "$tap" diff --cached --quiet; then
    echo "The tap lists 2D Games $version already."
else
    git -C "$tap" commit --quiet --message "2D Games $version"
fi
# Even with nothing new, a commit may be left from a push that failed.
git -C "$tap" push --quiet
echo "2D Games $version is published and listed."
