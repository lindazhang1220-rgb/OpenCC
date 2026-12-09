#!/bin/sh
set -eu

app=/Applications/Audacity.app
data="/Library/Application Support"
receiver="$data/audacity/modules/mod-opencc-stems.so"
expected=6e33729c270c3c229f5564f671af2b1dc8dd694382151cc7dbe4c743fdb0e1c2
previous=07aa7fd14c85390e07bc430fbca360fdefaf4ffc4ef6dccc11e073e0b4a9af9a

[ "${3:-/}" = "/" ] || exit 1
[ "$(/usr/bin/uname -m)" = arm64 ] || exit 1
[ -d "$app" ] && [ ! -L "$app" ] || exit 1
/usr/bin/codesign --verify --strict "$app" || exit 1
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app/Contents/Info.plist")
id=$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$app/Contents/Info.plist")
[ "$id" = org.audacityteam.audacity ] || exit 1
case "$version" in
  3.7.7|3.7.7.0) ;;
  3.7.9|3.7.9.0)
    executable="$app/Contents/MacOS/Audacity"
    [ -f "$executable" ] && [ ! -L "$executable" ] || exit 1
    identity=$(/usr/bin/shasum -a 256 "$executable" | /usr/bin/awk '{print $1}')
    [ "$identity" = 69e5b8bb6b9c4e0d1bf2ae67d024627eba726fb2b841b24b1b4bc6e2406169c4 ] || exit 1
    ;;
  *) exit 1 ;;
esac
if /usr/bin/pgrep -ix Audacity >/dev/null; then
  echo "Close Audacity before installing the OpenCC receiver." >&2
  exit 1
fi
for path in "$data" "$data/audacity" "$data/audacity/modules" "$receiver"; do
  [ ! -L "$path" ] || exit 1
done
if [ -e "$receiver" ]; then
  current=$(/usr/bin/shasum -a 256 "$receiver" | /usr/bin/awk '{print $1}')
  [ "$current" = "$expected" ] || [ "$current" = "$previous" ] || [ "$current" = "00bef859c37278a3943935aaaa11d474075d257a8e1bc5ec8f597074151eca97" ] || exit 1
fi
