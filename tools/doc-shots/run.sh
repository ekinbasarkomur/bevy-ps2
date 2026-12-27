#!/bin/bash
# Makes the pictures of Blender in docs/images/blender/, docs/images/workflow/ and
# docs/images/distances/ again.
#
#   tools/doc-shots/run.sh [path-to-blender]
#
# It opens a Blender window five times, for about half a minute each time, on a small scene the script builds
# in memory, and closes it. Blender runs with a settings folder of its own, made new in
# a temporary folder: your own settings, add-ons and list of recent files are neither
# read nor changed, and none of them can end up in a picture. Needs Blender 5.1 (the
# pictures were taken with 5.1.1) and Python with Pillow (requirements.txt).
set -e
cd "$(dirname "$0")/../.."
BLENDER=${1:-blender}
[ -x /Applications/Blender.app/Contents/MacOS/Blender ] && [ $# = 0 ] && BLENDER=/Applications/Blender.app/Contents/MacOS/Blender
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/config" "$WORK/scripts" "$WORK/raw"
export BLENDER_USER_CONFIG=$WORK/config BLENDER_USER_SCRIPTS=$WORK/scripts
# Settings without the splash screen, kept in the temporary folder.
"$BLENDER" -b --factory-startup --python-expr \
    "import bpy; bpy.context.preferences.view.show_splash = False; bpy.ops.wm.save_userpref()" > "$WORK/prefs.log" 2>&1
"$BLENDER" --window-geometry 0 0 1280 800 --python tools/doc-shots/blender_shots.py -- "$WORK/raw" > "$WORK/shots.log" 2>&1
grep "doc-shots:" "$WORK/shots.log" || true
python3 tools/doc-shots/crop.py "$WORK/raw" docs/images/blender
# The add-on's panel (docs/workflow/), on the yard of examples/workflow built in a game
# folder inside the temporary one.
mkdir -p "$WORK/addon" "$WORK/game"
"$BLENDER" --window-geometry 0 0 1280 800 --python tools/doc-shots/workflow_shots.py -- "$WORK/addon" "$WORK/game" > "$WORK/addon.log" 2>&1
grep "doc-shots:.*\(failed\|stopped\)" "$WORK/addon.log" || true
# Collections inside collections, in the Outliner (docs/workflow/addon.md).
"$BLENDER" --window-geometry 0 0 1280 800 --python tools/doc-shots/nesting_shots.py -- "$WORK/addon" > "$WORK/nesting.log" 2>&1
grep "doc-shots:" "$WORK/nesting.log" || true
python3 tools/doc-shots/crop.py "$WORK/addon" docs/images/workflow --addon
# The city of examples/city in Blender (docs/distances.md), from a copy of its folder
# inside the temporary one.
mkdir -p "$WORK/city-shots" "$WORK/city-game"
"$BLENDER" --window-geometry 0 0 1280 800 --python tools/doc-shots/city_shots.py -- "$WORK/city-shots" "$WORK/city-game" > "$WORK/city.log" 2>&1
grep "doc-shots:.*\(failed\|stopped\)" "$WORK/city.log" || true
python3 tools/doc-shots/crop.py "$WORK/city-shots" docs/images/distances --city
# The playground of examples/playground (docs/blender/playground.md).
mkdir -p "$WORK/playground-shots" "$WORK/playground-game"
"$BLENDER" --window-geometry 0 0 1280 800 --python tools/doc-shots/playground_shots.py -- "$WORK/playground-shots" "$WORK/playground-game" > "$WORK/playground.log" 2>&1
grep "doc-shots:.*\(failed\|stopped\)" "$WORK/playground.log" || true
python3 tools/doc-shots/crop.py "$WORK/playground-shots" docs/images/playground --playground
