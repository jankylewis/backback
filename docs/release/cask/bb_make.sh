#!/bin/bash
set -euo pipefail

archive="${1:?Pass the final notarised release zip}"
version="${2:?Pass the app version}"
case "$version" in
  *[!0-9.]*|'') echo 'refused: version must contain only digits and dots' >&2; exit 2 ;;
esac
test -f "$archive"
test "$(basename "$archive")" = "backback-v${version}-macos-arm64.zip" || {
  echo 'refused: archive name does not match the cask URL' >&2
  exit 2
}
unzip -Z1 "$archive" | grep -Fx 'backback.app/Contents/Info.plist' >/dev/null || {
  echo 'refused: archive does not contain backback.app' >&2
  exit 2
}
scratch="$(mktemp -d -t backback-cask)"
trap 'rm -rf "$scratch"' EXIT
ditto -x -k "$archive" "$scratch"
app="$scratch/backback.app"
test -d "$app"
actual_version="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")"
test "$actual_version" = "$version" || {
  echo 'refused: archive version does not match cask version' >&2
  exit 2
}
codesign --verify --deep --strict "$app"
if ! codesign -dv --verbose=4 "$app" 2>&1 | grep -F 'Authority=Developer ID Application:' >/dev/null; then
  echo 'refused: archive is not Developer ID signed' >&2
  exit 2
fi
xcrun stapler validate "$app"
spctl --assess --type execute "$app"
sha="$(shasum -a 256 "$archive" | awk '{print $1}')"
cat <<EOF
cask "backback" do
  version "$version"
  sha256 "$sha"

  url "https://github.com/jankylewis/backback/releases/download/v#{version}/backback-v#{version}-macos-arm64.zip"
  name "backback"
  desc "Lightweight macOS IDE for C#"
  homepage "https://github.com/jankylewis/backback"

  depends_on arch: :arm64
  depends_on macos: ">= :ventura"

  app "backback.app"
end
EOF
