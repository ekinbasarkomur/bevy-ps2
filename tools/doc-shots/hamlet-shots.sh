#!/bin/bash
# Takes the pictures of Blender that hamlet_shots.py describes, of a copy of
# examples/scene/art/Hamlet.blend, into <raw-folder>. Blender runs with a settings folder
# of its own, made new, as in tools/doc-shots/run.sh.
#
#   hamlet-shots.sh <repository> <raw-folder> [only-these-shots,...]
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$1; RAW=$2; ONLY=$3
BLENDER=${BLENDER:-/Applications/Blender.app/Contents/MacOS/Blender}
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/config" "$WORK/scripts" "$WORK/game/art" "$RAW"
cp "$REPO/examples/scene/art/Hamlet.blend" "$WORK/game/art/Hamlet.blend"
export BLENDER_USER_CONFIG=$WORK/config BLENDER_USER_SCRIPTS=$WORK/scripts
"$BLENDER" -b --factory-startup --python-expr \
    "import bpy; p = bpy.context.preferences; p.view.show_splash = False; p.filepaths.use_load_ui = False; p.filepaths.use_auto_save_temporary_files = False; bpy.ops.wm.save_userpref()" > "$WORK/prefs.log" 2>&1
"$BLENDER" --enable-event-simulate --window-geometry 0 0 1280 800 "$WORK/game/art/Hamlet.blend" \
    --python "$HERE/hamlet_shots.py" -- "$RAW" "$ONLY" > "$RAW/shots.log" 2>&1
grep "more-shots:" "$RAW/shots.log" || true
