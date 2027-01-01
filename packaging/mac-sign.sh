#!/bin/bash
# Signs the Mac package made by packaging/mac.sh, and has Apple notarise it, so that the games
# open without a warning.
#   packaging/mac-sign.sh ZIP FOLDER
# The signed package goes in FOLDER under the same name, and only if every step worked.
#
# SIGN_IDENTITY is the SHA-1 of a "Developer ID Application" certificate in the keychain.
# NOTARY_KEY_FILE, NOTARY_KEY_ID and NOTARY_ISSUER are an App Store Connect key.
#
# Kept apart from the build, which runs other people's code, so that none of it is near the
# certificate.
set -euo pipefail

fail() {
    echo "Not signed: $*" >&2
    exit 1
}

input="${1:?give the package}"
output="${2:?give a folder for the signed package}"
name="$(basename "$input")"
[[ "$name" =~ ^2d-games-[0-9]+\.[0-9]+\.[0-9]+-mac\.zip$ ]] || fail "$name is not a Mac package"
: "${SIGN_IDENTITY:?}" "${NOTARY_KEY_FILE:?}" "${NOTARY_KEY_ID:?}" "${NOTARY_ISSUER:?}"
notary=(--key "$NOTARY_KEY_FILE" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER")

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
ditto -x -k "$input" "$work/package"
games="$work/package/2D Games"

# Every game must be there, and nothing else.
for title in "$here"/*/title; do
    echo "$(cat "$title").app"
done | sort > "$work/expected"
find "$work/package" -mindepth 1 -maxdepth 1 ! -name "2D Games" > "$work/stray"
[ -d "$games" ] && [ ! -s "$work/stray" ] || fail "$name is not one folder called 2D Games"
find "$games" -mindepth 1 -maxdepth 1 -exec basename {} \; | sort > "$work/found"
diff "$work/expected" "$work/found" >&2 || fail "the games in $name are not the ones expected"

for app in "$games"/*.app; do
    codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$app"
    codesign --verify --deep --strict "$app"
done

# Apple looks at all of the apps at once, and gives each one a ticket.
ditto -c -k --keepParent "$games" "$work/for-apple.zip"
submitted=0
xcrun notarytool submit "$work/for-apple.zip" "${notary[@]}" --wait --timeout 2h \
    --output-format json > "$work/answer.json" || submitted=$?
cat "$work/answer.json"
echo
# The tool can succeed even when the answer is no.
status="$(plutil -extract status raw "$work/answer.json" 2>/dev/null)" || status="no answer"
if [ "$submitted" != 0 ] || [ "$status" != Accepted ]; then
    if id="$(plutil -extract id raw "$work/answer.json" 2>/dev/null)"; then
        xcrun notarytool log "$id" "${notary[@]}" >&2 || true
    fi
    fail "Apple did not accept the games: $status"
fi

for app in "$games"/*.app; do
    xcrun stapler staple "$app"
    # What the Mac itself will say when someone opens the app.
    spctl --assess --type execute --verbose "$app"
done

mkdir -p "$output"
ditto -c -k --keepParent "$games" "$work/$name"
mv "$work/$name" "$output/$name"
echo "$output/$name"
