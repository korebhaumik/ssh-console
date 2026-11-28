#!/bin/sh
# Compile the checked-in master into all standard macOS icon representations.
set -eu
cd "$(dirname "$0")/.."
icon_temp="$(mktemp -d "${TMPDIR:-/tmp}/console-icon.XXXXXX")"
trap 'rm -rf "$icon_temp"' EXIT HUP INT TERM
icon_set="$icon_temp/Console.iconset"
mkdir "$icon_set"
for size in 16 32 128 256 512; do
    /usr/bin/sips -z "$size" "$size" assets/icon.png \
        --out "$icon_set/icon_${size}x${size}.png" >/dev/null
    retina_size=$((size * 2))
    /usr/bin/sips -z "$retina_size" "$retina_size" assets/icon.png \
        --out "$icon_set/icon_${size}x${size}@2x.png" >/dev/null
done
/usr/bin/iconutil -c icns "$icon_set" -o assets/Console.icns
