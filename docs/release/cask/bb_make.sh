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
unzip -Z1 "$archive" | grep -Fxq 'backback.app/Contents/Info.plist' || {
  echo 'refused: archive does not contain backback.app' >&2
  exit 2
}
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
