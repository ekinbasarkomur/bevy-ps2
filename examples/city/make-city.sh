#!/bin/bash
# Makes this example's Blender file and its exports again:
#
#   examples/city/make-city.sh [path-to-blender]
#
#   art/City.blend                    the city, set up through the add-on's properties
#   assets/levels/LVL_City_*.glb      the eight tiles
#   assets/collision/COL_City_*.glb   what is walked on and into
#   assets/props/PROP_*.glb           block, tower (three files), rotunda, car, bin, lamp
#   assets/characters/CH_Walker.glb   the figure of the pedestrians and the player
#
# Blender runs without a window, with a settings folder of its own (yours is neither
# read nor changed), and saves the .blend in a temporary game folder, so that the file
# remembers no folder of this computer. Needs Blender 4.2 or later (made with 5.1) and
# the list assets/properties.json, which `./x props city` writes from the game's kinds.
set -e
cd "$(dirname "$0")"
BLENDER=${1:-blender}
[ -x /Applications/Blender.app/Contents/MacOS/Blender ] && [ $# = 0 ] && BLENDER=/Applications/Blender.app/Contents/MacOS/Blender
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/config" "$WORK/scripts"
export BLENDER_USER_CONFIG=$WORK/config BLENDER_USER_SCRIPTS=$WORK/scripts BLENDER_USER_EXTENSIONS=$WORK/extensions
"$BLENDER" -b --factory-startup --python make-city.py -- "$WORK" > "$WORK/said.txt" 2>&1 || { cat "$WORK/said.txt"; exit 1; }
grep -a -E "^make-city:|Traceback|Error" "$WORK/said.txt" || true
[ -f "$WORK/city/art/City.blend" ] || { cat "$WORK/said.txt"; exit 1; }
mkdir -p art
cp "$WORK/city/art/City.blend" art/City.blend
for folder in levels collision props characters; do
    rm -rf "assets/$folder"; cp -r "$WORK/city/assets/$folder" "assets/$folder"
done
du -sh art/City.blend assets/levels assets/collision assets/props assets/characters
