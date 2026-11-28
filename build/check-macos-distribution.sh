#!/bin/sh
# Read-only checks on the assembled installer or a Finder-extracted copy.
set -eu
app=${1:?Usage: sh build/check-macos-distribution.sh /path/to/OpenCC.app}
plist="$app/Contents/Info.plist"
identifier=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$plist")
if [ "$identifier" != org.openstems.opencc.installer ]; then
    echo "Expected the OpenCC installer bundle." >&2
    exit 1
fi
executable=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$plist")
/usr/bin/shasum -a 256 "$app/Contents/MacOS/$executable"
/usr/bin/codesign --verify --deep --strict "$app"
/usr/bin/codesign -dv "$app"
policy=0
assessment=0
/usr/bin/syspolicy_check distribution "$app" || policy=$?
/usr/sbin/spctl --assess --type execute --verbose=4 "$app" || assessment=$?
printf 'syspolicy_check=%s spctl=%s\n' "$policy" "$assessment"
[ "$policy" -eq 0 ] && [ "$assessment" -eq 0 ]
