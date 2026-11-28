#!/bin/bash
set -euo pipefail

: "${BACKBACK_DEVELOPER_ID:?Set the Developer ID Application certificate name}"
: "${BACKBACK_NOTARY_PROFILE:?Set the notarytool keychain profile name}"
repo_dir="$(cd "$(dirname "$0")/../../.." && pwd)"
app_dir="${1:-$repo_dir/.target/bundle/backback.app}"
archive="${app_dir%.app}.notary.zip"
test -d "$app_dir"
version="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app_dir/Contents/Info.plist")"
release_zip="${app_dir%.app}-v${version}-macos-$(uname -m).zip"
case "$BACKBACK_DEVELOPER_ID" in
  'Developer ID Application:'*) ;;
  *) echo 'refused: signing identity must be Developer ID Application' >&2; exit 2 ;;
esac
if ! security find-identity -v -p codesigning | grep -F "\"$BACKBACK_DEVELOPER_ID\"" >/dev/null; then
  echo 'refused: requested Developer ID Application identity is unavailable' >&2
  exit 2
fi
codesign --force --options runtime --timestamp --sign "$BACKBACK_DEVELOPER_ID" "$app_dir/Contents/Resources/bb"
codesign --force --options runtime --timestamp --sign "$BACKBACK_DEVELOPER_ID" "$app_dir/Contents/MacOS/backback"
codesign --force --options runtime --timestamp --sign "$BACKBACK_DEVELOPER_ID" "$app_dir"
codesign --verify --deep --strict --verbose=2 "$app_dir"
ditto -c -k --keepParent "$app_dir" "$archive"
notary_result="$(mktemp -t backback-notary)"
trap 'rm -f "$notary_result"' EXIT
xcrun notarytool submit "$archive" --keychain-profile "$BACKBACK_NOTARY_PROFILE" --wait --output-format json > "$notary_result"
python3 - "$notary_result" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as result:
    status = json.load(result).get("status")
if status != "Accepted":
    raise SystemExit(f"notarisation was not accepted: {status}")
print("notarisation: Accepted")
PY
xcrun stapler staple "$app_dir"
xcrun stapler validate "$app_dir"
codesign --verify --deep --strict "$app_dir"
spctl --assess --type execute "$app_dir"
ditto -c -k --keepParent "$app_dir" "$release_zip"
unzip -tq "$release_zip"
shasum -a 256 "$release_zip"
echo "$release_zip"
