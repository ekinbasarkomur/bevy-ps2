#!/bin/bash
# Makes the Blender add-on's zip: target/bevy_ps2_props.zip (or the path given).
#
#   tools/blender/build-addon.sh [out.zip]
#
# Install it in Blender with Edit > Preferences > Add-ons > Install from Disk (in
# Blender 4.2 and later also Get Extensions > Install from Disk). The zip carries
# copies of the three files of tools/ the add-on shares with the converter, so that it
# checks a scene by the same rules: props.py, lod.py and engine-properties.json.
set -e
cd "$(dirname "$0")/../.."
OUT=${1:-target/bevy_ps2_props.zip}
case "$OUT" in /*) ;; *) OUT=$PWD/$OUT ;; esac
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/bevy_ps2_props" "$(dirname "$OUT")"
cp tools/blender/bevy_ps2_props/*.py tools/blender/bevy_ps2_props/blender_manifest.toml "$WORK/bevy_ps2_props/"
cp tools/props.py tools/lod.py tools/engine-properties.json LICENSE "$WORK/bevy_ps2_props/"
rm -f "$OUT"
# (Fixed dates and order: the same files give the same zip.)
find "$WORK/bevy_ps2_props" -exec touch -t 202001010000 {} +
(cd "$WORK" && find bevy_ps2_props -type f | LC_ALL=C sort | zip -q -X "$OUT" -@)
echo "build-addon: $(basename "$OUT"): $(unzip -l "$OUT" | tail -1 | awk '{print $2}') files, $(wc -c < "$OUT" | tr -d ' ') bytes"
