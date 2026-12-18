#!/bin/bash
# One command for every platform and mode.
#
#   ./x <ps2|pc|web> <game> [--release] [--test | --run]
#   ./x new <name>               start your own game in games/<name>/ from a template
#
# <game> is a folder in games/ (your own) or examples/ (the engine's).
#
#   ./x pc quads                 debug build for this machine
#   ./x pc quads --run           ... and run it in a window: keyboard, sound; Esc closes it
#   ./x web quads --release      release build for the browser → target/web/release/
#   ./x web quads --run          ... and serve it on http://localhost:8000/
#   ./x ps2 quads --release      release build for the console → target/ps2/release/quads.elf
#   ./x ps2 quads --test         build, run on the console, exit with the test's status
#   ./x ps2 quads --release --iso  also build a bootable disc image → target/ps2/release/quads.iso
#
# Asset files: everything in examples/<example>/assets/ is what the game reads by name.
# ./x prepares them (Blender scenes .glb become .scn, pictures become .qoi; see
# tools/assets.py) and puts the results where each platform looks for them.
#
# --test works the same on all three: the program prints "PS2TEST status=N" and that N is
# the exit code. Debug builds keep overflow checks and debug assertions; release builds do not.
#
# Environment: PS2HOSTNAME (console IP, for ps2 --test/--run), PS2DEV_IMAGE (Docker image
# with the PS2 toolchain, default ps2dev-local).
set -e
cd "$(dirname "$0")"
PATH=$HOME/.cargo/bin:$PATH
usage() { sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'; exit 64; }

PLATFORM=${1:-}; NAME=${2:-}; shift 2 2>/dev/null || usage
if [ "$PLATFORM" = new ]; then
    # A cargo package name: lower-case letters, digits, "-" and "_"; 8 at most, so the
    # program and its files keep short names on a disc.
    [[ $NAME =~ ^[a-z][a-z0-9_-]{0,7}$ ]] || { echo "name must be 1-8 of a-z, 0-9, - or _, starting with a letter"; exit 64; }
    [ -e "games/$NAME" ] || [ -e "examples/$NAME" ] && { echo "$NAME already exists"; exit 64; }
    # The starter's code, plus the example level's sources and exports to begin from.
    mkdir -p games; cp -r tools/template "games/$NAME"; cp -r examples/scene/art examples/scene/assets "games/$NAME/"
    sed -i "s/GAME_NAME/$NAME/g; s/GAME_LIB/${NAME//-/_}/g" "games/$NAME/Cargo.toml" "games/$NAME/src/"*.rs
    echo "created games/$NAME (art/, assets/, src/): ./x web $NAME --run"
    exit 0
fi
PROFILE=debug; ACTION=build
for arg in "$@"; do
    case $arg in
        --release) PROFILE=release ;;
        --test) ACTION=test ;;
        --run) ACTION=run ;;
        --iso) ACTION=iso ;;
        *) usage ;;
    esac
done
if [ -d "games/$NAME" ]; then HOME_DIR=games/$NAME; else HOME_DIR=examples/$NAME; fi
[ -d "$HOME_DIR" ] || { echo "no such game: $NAME (have: $(ls -d games/*/ examples/*/ 2>/dev/null | xargs -n1 basename | tr '\n' ' '))"; exit 64; }
FLAGS=(-p "$NAME"); [ $PROFILE = release ] && FLAGS+=(--release)
# The example's asset files, converted for the console, land in target/assets/<example>/.
ASSETS=target/assets/$NAME
python3 tools/assets.py "$HOME_DIR/assets" "$ASSETS"
# Copies the prepared asset files into a folder, if there are any.
# The folder is shared by every game built for that platform, so the files the previous
# build put there are removed first (their names are kept in a list beside them): a game
# must never find a file it no longer has.
assets_to() {
    if [ -f "$1/.asset-files" ]; then
        (cd "$1" && while IFS= read -r old; do rm -f -- "$old"; done < .asset-files; find . -mindepth 1 -type d -empty -delete)
    fi
    (cd "$ASSETS" && find . -type f | sed 's|^\./||') > "$1/.asset-files"
    [ -n "$(ls -A "$ASSETS")" ] && cp -r "$ASSETS"/. "$1"/ || true
}
LIB=${NAME//-/_}          # cargo names libraries with "_" for "-"

case $PLATFORM in
ps2)
    # 1. Rust → static library for the PS2's CPU. 2. PS2 toolchain links it with PS2SDK.
    # 3. Patch float compares, reject instructions the PS2 lacks. 4. Check the size budget.
    # (--crate-type: a static library only, so link-time optimisation can drop unused code.)
    RUSTFLAGS="--cfg crossbeam_no_atomic" cargo rustc "${FLAGS[@]}" --lib --crate-type staticlib --target ps2-ee.json \
        -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem
    OUT=target/ps2/$PROFILE; mkdir -p "$OUT"
    # Remove the last build's program first: if linking fails, there must be nothing to
    # mistake for the new one.
    rm -f "$OUT/$NAME.elf"
    docker run --rm -u "$(id -u):$(id -g)" -v "$PWD":/src -w /src "${PS2DEV_IMAGE:-ps2dev-local}" \
        make -s -f tools/link.mk NAME="$NAME" LIB="$LIB" PROFILE="$PROFILE" 2>&1 |
        grep -v "linking abicalls files with non-abicalls" || true
    ELF=$OUT/$NAME.elf
    [ -f "$ELF" ] || { echo "link failed"; exit 1; }
    python3 -I tools/r5900-fixup.py "$ELF"
    python3 -I tools/elf-size.py "$ELF"
    assets_to "$OUT"                    # ps2client serves host: from the ELF's folder
    # The console's sound driver, loaded by games that use sound (part of PS2SDK, LGPL).
    [ -f "$OUT/audsrv.irx" ] || docker run --rm "${PS2DEV_IMAGE:-ps2dev-local}" cat /usr/local/ps2dev/ps2sdk/iop/irx/audsrv.irx > "$OUT/audsrv.irx"
    case $ACTION in
        build) echo "built $ELF" ;;
        test)  tools/ps2-test "$ELF" ;;
        run)   tools/ps2-test -t 5 "$ELF" || true ;;   # start it and leave it running
        iso)   # The game's ID: `id = "SLUS_990.42"` under [package.metadata.ps2] in its Cargo.toml.
               ID=$(sed -n '/^\[package\.metadata\.ps2\]/,/^\[/s/^id *= *"\(.*\)"/\1/p' "$HOME_DIR/Cargo.toml")
               tools/make-iso.sh "$ELF" "$ASSETS" "$OUT/$NAME.iso" $ID ;;
    esac ;;
pc)
    # --run: in a window, with the keyboard and sound (the `window` feature of bevy_ps2,
    # for games that use that crate). Tests and plain builds stay without it.
    [ $ACTION = run ] && grep -q '^bevy_ps2[ .=]' "$HOME_DIR/Cargo.toml" && FLAGS+=(--features bevy_ps2/window)
    cargo build "${FLAGS[@]}"
    BIN=target/$PROFILE/$NAME
    case $ACTION in
        build) echo "built $BIN" ;;
        test)  tools/pc-test "$BIN" "$ASSETS" ;;
        run)   RUN=target/pc/$PROFILE/$NAME; mkdir -p "$RUN"; assets_to "$RUN"
               (cd "$RUN" && "$OLDPWD/$BIN") ;;
    esac ;;
web)
    # Stack as small as the PS2's. The memory limit is the allocator's, the same number as
    # on the console unless the page's address raises it with ?ram=<MB>; the cap here only
    # keeps a runaway program from taking the browser's memory.
    RUSTFLAGS="-C link-arg=-zstack-size=131072 -C link-arg=--max-memory=1073741824" \
        cargo rustc "${FLAGS[@]}" --lib --crate-type cdylib --target wasm32-unknown-unknown
    OUT=target/web/$PROFILE; mkdir -p "$OUT"
    cp "target/wasm32-unknown-unknown/$PROFILE/$LIB.wasm" "$OUT/$NAME.wasm"
    cp web/index.html web/ps2.js "$OUT/"
    assets_to "$OUT"
    # The page and the test runner load the files named here before starting the game.
    python3 -I -c 'import json,os,sys; d=sys.argv[1]; print(json.dumps(sorted(os.path.relpath(os.path.join(r,f),d).replace(os.sep,"/") for r,_,fs in os.walk(d) for f in fs)))' "$ASSETS" > "$OUT/$NAME.files.json"
    case $ACTION in
        build) echo "built $OUT/$NAME.wasm" ;;
        test)  node tools/web-test.mjs "$OUT/$NAME.wasm" ;;
        run)   echo "open http://localhost:8000/?game=$NAME   (Ctrl-C to stop)"
               python3 -m http.server 8000 --bind 0.0.0.0 --directory "$OUT" ;;
    esac ;;
*) usage ;;
esac
