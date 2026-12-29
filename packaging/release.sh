#!/bin/sh
# Publishes one game: checks that everything is committed, pushed and passing, then pushes
# the tag that makes GitHub build and release it.
#   packaging/release.sh GAME VERSION, such as: packaging/release.sh clean-plate 0.1.2
set -eu
cd "$(dirname "$0")/.."

fail() {
    echo "Not released: $*" >&2
    exit 1
}

[ $# -eq 2 ] || fail "give a game and a version, such as clean-plate 0.1.2"
game="$1"
version="$2"
tag="$game-v$version"

case "$game" in
    "" | *[!a-z0-9-]*) fail "'$game' is not a game's name" ;;
esac
[ -f "packaging/$game/title" ] || fail "there is no game called $game"

case "$version" in
    *[!0-9.]* | .* | *. | *..* | *.*.*.*) fail "'$version' is not a version such as 0.1.2" ;;
    *.*.*) ;;
    *) fail "'$version' is not a version such as 0.1.2" ;;
esac

[ "$(git branch --show-current)" = main ] || fail "this is not the main branch"
[ -z "$(git status --porcelain)" ] || fail "some changes are not committed (see git status)"
git fetch --quiet --tags origin main || fail "GitHub could not be reached"
commit="$(git rev-parse HEAD)"
[ "$commit" = "$(git rev-parse FETCH_HEAD)" ] || fail "main here and on GitHub differ"

last="$(git tag --list "$game-v*" --sort=-version:refname | head -n 1)"
newest="$(printf '%s\n%s\n' "$last" "$tag" | sort -V | tail -n 1)"
if [ "$tag" = "$last" ] || [ "$newest" != "$tag" ]; then
    fail "$last is already out, so the version must be higher"
fi

cargo fmt --check || fail "the formatting check failed"
cargo clippy --locked --all-targets --quiet -- -D warnings || fail "the linter found problems"
cargo test --locked --quiet || fail "a test failed"

git tag "$tag" "$commit"
if ! git push --quiet origin "refs/tags/$tag"; then
    git tag --delete "$tag" > /dev/null
    fail "the tag could not be pushed"
fi
echo "Pushed $tag, at: $(git log -1 --format=%s "$commit")"
echo "GitHub now builds, tries and publishes it. Push at most three tags at a time."
