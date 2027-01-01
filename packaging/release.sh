#!/bin/sh
# Publishes up to three games: checks that everything is committed, pushed and passing, then
# pushes the tags that make GitHub build and release them. The tests need cargo-nextest.
#   packaging/release.sh GAME VERSION [GAME VERSION]...
# such as: packaging/release.sh clean-plate 0.1.2 gem-drop 0.1.3
# The name "mac" stands for the Mac package, which holds every game and has one version:
#   packaging/release.sh mac 1.0.0
set -eu
cd "$(dirname "$0")/.."

fail() {
    echo "Not released: $*" >&2
    exit 1
}

[ $# -ge 2 ] && [ $(($# % 2)) -eq 0 ] ||
    fail "give a game and a version, such as clean-plate 0.1.2"
# GitHub starts nothing when more than three tags arrive at once.
[ $# -le 6 ] || fail "give at most three games at a time"

games=" "
tags=""
while [ $# -gt 0 ]; do
    game="$1"
    version="$2"
    shift 2

    case "$game" in
        "" | *[!a-z0-9-]*) fail "'$game' is not a game's name" ;;
    esac
    [ "$game" = mac ] || [ -f "packaging/$game/title" ] || fail "there is no game called $game"
    case "$games" in
        *" $game "*) fail "$game is named twice" ;;
    esac

    case "$version" in
        *[!0-9.]* | .* | *. | *..* | *.*.*.*) fail "'$version' is not a version such as 0.1.2" ;;
        *.*.*) ;;
        *) fail "'$version' is not a version such as 0.1.2" ;;
    esac

    games="$games$game "
    # Without the v, GitHub does not take the Mac package for a Raspberry Pi game.
    case "$game" in
        mac) tags="$tags mac-$version" ;;
        *) tags="$tags $game-v$version" ;;
    esac
done

[ "$(git branch --show-current)" = main ] || fail "this is not the main branch"
[ -z "$(git status --porcelain)" ] || fail "some changes are not committed (see git status)"
git fetch --quiet --tags origin main || fail "GitHub could not be reached"
commit="$(git rev-parse HEAD)"
[ "$commit" = "$(git rev-parse FETCH_HEAD)" ] || fail "main here and on GitHub differ"

for tag in $tags; do
    before_version="${tag%"${tag##*[!0-9.]}"}"
    last="$(git tag --list "$before_version[0-9]*" --sort=-version:refname | head -n 1)"
    newest="$(printf '%s\n%s\n' "$last" "$tag" | sort -V | tail -n 1)"
    if [ "$tag" = "$last" ] || [ "$newest" != "$tag" ]; then
        fail "$last is already out, so the version must be higher"
    fi
done

cargo nextest --version > /dev/null 2>&1 ||
    fail "cargo-nextest is missing: brew install cargo-nextest, or cargo install --locked cargo-nextest"

cargo fmt --check || fail "the formatting check failed"
cargo clippy --locked --all-targets --quiet -- -D warnings || fail "the linter found problems"
cargo nextest run --locked --status-level fail || fail "a test failed"

# All of the tags go, or none of them.
for tag in $tags; do
    git tag "$tag" "$commit"
done
# The names hold no spaces, so each word is one tag.
if ! git push --quiet --atomic origin $tags; then
    git tag --delete $tags > /dev/null
    fail "the tags could not be pushed"
fi
echo "Pushed$tags, at: $(git log -1 --format=%s "$commit")"
echo "GitHub now builds, tries and publishes each one."
