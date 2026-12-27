#!/bin/bash
# Makes the pictures of the running city in docs/images/distances/ again.
#
#   tools/doc-shots/city-frames.sh
#
# It builds examples/city for the PC with its photo tour (the feature `shots`:
# examples/city/src/shots.rs), which puts the camera in one place after another and
# prints the frame to keep of each. The game is then run once for each picture, with
# PS2_DUMP_FRAME naming that frame, and city_frames.py cuts the frames and puts them
# side by side. Nothing opens a window. Needs Python with Pillow (requirements.txt).
set -e
cd "$(dirname "$0")/../.."
ROOT=$PWD
WORK=$(mktemp -d); trap 'rm -rf "$WORK"' EXIT
./x pc city --release --features=shots > "$WORK/build.log" 2>&1 || { tail -20 "$WORK/build.log"; exit 1; }
cp -r target/assets/city/. "$WORK/"
cd "$WORK"
# The list: "shot <name> <frame> <triangles> <meshes drawn>" for each. (The game does not end by itself.)
PS2_FAST=1 PS2_SELF_PLAY=1 timeout 60 "$ROOT/target/release/city" 2>&1 | grep "^shot " > shots.txt || true
while read -r _ name frame _; do
    PS2_FAST=1 PS2_SELF_PLAY=1 PS2_DUMP="$WORK/$name.ppm" PS2_DUMP_FRAME=$frame timeout 60 "$ROOT/target/release/city" > /dev/null 2>&1 &
    game=$!
    # Until the frame is written whole (a 640 by 512 picture is just under a megabyte).
    for _ in $(seq 1 600); do
        [ -f "$name.ppm" ] && [ "$(wc -c < "$name.ppm")" -gt 900000 ] && break
        sleep 0.1
    done
    kill $game 2>/dev/null || true; wait $game 2>/dev/null || true
    echo "city-frames: $name (frame $frame)"
done < shots.txt
cd "$ROOT"
python3 tools/doc-shots/city_frames.py "$WORK" docs/images/distances
# The game as it is, without the photo tour, for whoever runs it next.
./x pc city --release > /dev/null 2>&1
