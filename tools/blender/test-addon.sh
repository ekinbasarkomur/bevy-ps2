#!/bin/bash
# Runs the Blender add-on's test: builds the zip, installs it in a Blender without a
# window and with a settings folder of its own (yours is neither read nor changed), and
# drives it the way a person would (tools/blender/test_addon.py).
#
#   tools/blender/test-addon.sh [path-to-blender]
#
# Needs Blender 4.2 or later. Not part of CI: the CI machines have no Blender.
set -e
cd "$(dirname "$0")/../.."
BLENDER=${1:-blender}
[ -x /Applications/Blender.app/Contents/MacOS/Blender ] && [ $# = 0 ] && BLENDER=/Applications/Blender.app/Contents/MacOS/Blender
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/config" "$WORK/scripts"
tools/blender/build-addon.sh "$WORK/bevy_ps2_props.zip"
export BLENDER_USER_CONFIG=$WORK/config BLENDER_USER_SCRIPTS=$WORK/scripts BLENDER_USER_EXTENSIONS=$WORK/extensions
"$BLENDER" -b --factory-startup --python tools/blender/test_addon.py -- "$WORK/bevy_ps2_props.zip" "$WORK" 2>&1 \
    | grep -a -E "^  (ok|FAIL)|^      |^addon-test:|Traceback|^  File|Error" > "$WORK/said.txt" || true
cat "$WORK/said.txt"
grep -q "^addon-test: PASS" "$WORK/said.txt"
