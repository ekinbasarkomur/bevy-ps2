#!/bin/bash
# One command for every platform and mode.
#
#   ./x <ps2|pc|web> <game> [--release] [--test | --run] [--features=<list>] [--opt=<setting>]
#   ./x new <name>               start your own game in games/<name>/ from a template
#   ./x new <path>               ... or in a folder of its own anywhere, e.g. ~/games/mygame
#   ./x props <game>             write the game's list of properties and kinds → <game>/assets/properties.json
#   ./x gallery [--run]          every example on one web site, with its code → target/gallery/
#   ./x gallery --docs [--run]   only the book (docs/ as web pages) → target/gallery/docs/
#
# <game> is a folder in games/ (your own) or examples/ (the engine's), given by name, or
# the path of a game that lives outside this repository (a path has a "/" in it; "." is
# the current folder). See docs/own-repository.md.
#
#   ./x pc quads                 debug build for this machine
#   ./x pc quads --run           ... and run it in a window: keyboard, sound; Esc closes it
#   ./x web quads --release      release build for the browser → target/web/release/
#   ./x web quads --run          ... and serve it on http://localhost:8000/
#   ./x ps2 quads --release      release build for the console → target/ps2/release/quads.elf
#   ./x ps2 quads --test         build, run on the console, exit with the test's status
#   ./x ps2 quads --release --iso  also build a bootable disc image → target/ps2/release/quads.iso
#   ./x web ~/games/mygame --run a game in a folder of its own; it builds into its own target/
#   ./x pc rally --report        also list the meshes, textures and sizes against a PS2's budgets
#   ./x ps2 rally --release --features=bevy_ps2/frame-log   cargo features, on every platform
#   ./x ps2 rally --release --opt=size-fast-frame   the console build in another compiler setting
#   ./x ps2 rally --release --opt=all --test   in every setting, one after another; a table of sizes
#
# --opt=<setting> (console release builds only; PC and web builds refuse it): default
# (what a build without --opt is: opt-level 2), size, size-one-unit, size-fast-frame,
# size-fast-engine (tools/build-settings/, docs/build-settings.md). With --opt=all each
# program is kept as target/ps2/release/<game>-<setting>.elf and <game>.elf is the default.
#
# Asset files: everything in <game>/assets/ is what the game reads by name.
# ./x prepares them (Blender scenes .glb become .scn, pictures become .qoi; see
# tools/assets.py) and puts the results where each platform looks for them.
#
# Every build ends with one line on what the assets hold (triangles, textures and the
# video memory they take, sound, bytes), and a warning where a PS2's budget is exceeded or
# close; --report prints the lists behind it (tools/build-report.py, docs/performance.md).
#
# A game that registers kinds or properties (app.add_kind, app.property, ...) has a list of
# them in assets/properties.json, for the converter's checks and the Blender add-on. Every
# build brings it up to date first when the game's code has changed (a PC build of the game
# with bevy_ps2's `describe` feature, in target/describe/, run once); --no-props leaves the
# step out, and ./x props <game> does only that step, for any game (docs/workflow/).
#
# --test works the same on all three: the program prints "PS2TEST status=N" and that N is
# the exit code. Debug builds keep overflow checks and debug assertions; release builds do not.
#
# A game outside this repository is a cargo package of its own, with its own Cargo.lock
# and target/. It is built with this checkout's crates, tools and Rust toolchain, whatever
# its Cargo.toml says about where the engine comes from; nothing here is written to.
#
# Environment: PS2HOSTNAME (console IP, for ps2 --test/--run), PS2DEV_IMAGE (Docker image
# with the PS2 toolchain, default ps2dev-local).
set -e
CALLED_FROM=$PWD
cd "$(dirname "$0")"
PATH=$HOME/.cargo/bin:$PATH
usage() { sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'; exit 64; }
# The value of `key = "..."` in a Cargo.toml: the first one under the heading given.
#   toml <file> <heading> <key>
toml() { sed -n "/^\[$2\]/,/^\[/s/^$3 *= *\"\(.*\)\"/\1/p" "$1" | head -n 1; }
# The same for a whole number, `key = 8` (a comment may follow it).
tomln() { sed -n "/^\[$2\]/,/^\[/s/^$3 *= *\([0-9][0-9]*\) *\(#.*\)\{0,1\}$/\1/p" "$1" | head -n 1; }
# Replaces the template's placeholders in the files named (without `sed -i`, which GNU
# and BSD sed spell differently).
#   fill <sed expression> <file>...
fill() {
    local expression=$1 file text; shift
    for file in "$@"; do text=$(sed "$expression" "$file"); printf '%s\n' "$text" > "$file"; done
}

# The examples' gallery is a tool of its own: tools/gallery.py, docs/gallery.md.
if [ "${1:-}" = gallery ]; then shift; exec python3 tools/gallery.py "$@"; fi
PLATFORM=${1:-}; NAME=${2:-}; shift 2 2>/dev/null || usage
if [ "$PLATFORM" = new ]; then
    # With a "/" it is a folder of its own, outside this repository; otherwise games/<name>.
    DEST=games/$NAME
    if [[ $NAME == */* ]]; then
        DEST=${NAME%/}; [[ $DEST == /* ]] || DEST=$CALLED_FROM/$DEST
        NAME=$(basename "$DEST")
    fi
    # A cargo package name: lower-case letters, digits, "-" and "_"; 8 at most, so the
    # program and its files keep short names on a disc.
    [[ $NAME =~ ^[a-z][a-z0-9_-]{0,7}$ ]] || { echo "name must be 1-8 of a-z, 0-9, - or _, starting with a letter"; exit 64; }
    if [ "$DEST" = "games/$NAME" ]; then
        [ -e "games/$NAME" ] || [ -e "examples/$NAME" ] && { echo "$NAME already exists"; exit 64; }
        mkdir -p games
    else
        mkdir -p "$(dirname "$DEST")"; DEST=$(cd "$(dirname "$DEST")" && pwd)/$NAME
        [ -e "$DEST" ] && { echo "$DEST already exists"; exit 64; }
    fi
    # The starter's code, plus the example level's sources and exports to begin from.
    cp -r tools/template "$DEST"; cp -r examples/scene/art examples/scene/assets "$DEST/"
    if [ "$DEST" = "games/$NAME" ]; then
        fill "s/GAME_NAME/$NAME/g; s/GAME_LIB/${NAME//-/_}/g" "$DEST/Cargo.toml" "$DEST/src/"*.rs
        echo "created games/$NAME (art/, assets/, src/): ./x web $NAME --run"
        exit 0
    fi
    # A game in a folder of its own: a package that names the engine by its git tag, a
    # small ./x that hands over to the engine's, and what a repository wants beside them.
    cp tools/template-own/Cargo.toml tools/template-own/x "$DEST/"
    cp tools/template-own/README "$DEST/README.md"; cp tools/template-own/gitignore "$DEST/.gitignore"
    fill "s/GAME_NAME/$NAME/g; s/GAME_LIB/${NAME//-/_}/g
          s|ENGINE_URL|$(toml Cargo.toml workspace.package repository)|g
          s/ENGINE_VERSION/$(toml Cargo.toml workspace.package version)/g
          s/ENGINE_EDITION/$(toml Cargo.toml workspace.package edition)/g" \
        "$DEST/Cargo.toml" "$DEST/README.md" "$DEST/x" "$DEST/src/"*.rs
    # The starter's own notes name the commands for a game in games/.
    fill "s|\./x web $NAME --run |./x web --run |; s|\./x ps2 $NAME --release --run|./x ps2 --release --run|" "$DEST/src/lib.rs"
    chmod +x "$DEST/x"
    echo "created $DEST (art/, assets/, src/, its own Cargo.toml and ./x): cd $DEST && ./x web --run"
    exit 0
fi
PROFILE=debug; ACTION=build; REPORT=; FEATURES=; OPT=default; PROPS=auto
[ "$PLATFORM" != props ] || { PROPS=only; [ $# = 0 ] || usage; }
for arg in "$@"; do
    case $arg in
        --no-props) PROPS= ;;
        --features=*) FEATURES=${arg#--features=} ;;
        --opt=*) OPT=${arg#--opt=} ;;
        --release) PROFILE=release ;;
        --test) ACTION=test ;;
        --run) ACTION=run ;;
        --iso) ACTION=iso ;;
        --report) REPORT=--full ;;
        *) usage ;;
    esac
done
# The console's compiler settings, in the order --opt=all builds them: each but default
# is a cargo config file in tools/build-settings/ (README.md there).
SETTINGS="default size size-one-unit size-fast-frame size-fast-engine"
case " $SETTINGS all " in
    *" $OPT "*) ;;
    *) echo "no build setting \"$OPT\": --opt= takes one of: $SETTINGS all"; exit 64 ;;
esac
if [ "$OPT" != default ]; then
    [ "$PLATFORM" = ps2 ] || { echo "--opt is for console builds: PC and web builds always use the workspace's opt-level 2 (docs/build-settings.md)"; exit 64; }
    [ $PROFILE = release ] || { echo "--opt needs --release: the settings change the console's release build, not the debug one"; exit 64; }
    [ "$OPT" != all ] || [ $ACTION = build ] || [ $ACTION = test ] ||
        { echo "--opt=all builds (and with --test runs) each setting in turn; --run and --iso take one setting"; exit 64; }
    [ "$OPT" != all ] || [ $ACTION != test ] || [ -n "${PS2HOSTNAME:-}" ] ||
        { echo "--opt=all --test runs each program on the console: set PS2HOSTNAME to its address first"; exit 64; }
fi
# Where the game is, what cargo is told to build, and where the build goes (T).
ENGINE=$(pwd -P); T=target; OWN=
if [[ $NAME == */* || $NAME == . || $NAME == .. ]]; then
    # A path: a game in a folder of its own, unless it points into games/ or examples/.
    HOME_DIR=$(cd "$CALLED_FROM" && cd "$NAME" 2>/dev/null && pwd -P) || { echo "$NAME is not a game: there is no such folder"; exit 64; }
    case $(dirname "$HOME_DIR") in
        "$ENGINE/games"|"$ENGINE/examples") NAME=$(basename "$HOME_DIR"); HOME_DIR=${HOME_DIR#"$ENGINE"/} ;;
        *) OWN=1 ;;
    esac
elif [ -d "games/$NAME" ]; then HOME_DIR=games/$NAME; else HOME_DIR=examples/$NAME; fi
if [ -z "$OWN" ]; then
    [ -d "$HOME_DIR" ] || { echo "no such game: $NAME (have: $(ls -d games/*/ examples/*/ 2>/dev/null | xargs -n1 basename | tr '\n' ' '))"; exit 64; }
    FLAGS=(-p "$NAME"); DESCRIBE=(-p "$NAME")
else
    [ -f "$HOME_DIR/Cargo.toml" ] && [ -d "$HOME_DIR/src" ] ||
        { echo "$HOME_DIR is not a game: a game is a folder with a Cargo.toml and src/ (./x new <path> makes one)"; exit 64; }
    NAME=$(toml "$HOME_DIR/Cargo.toml" package name)
    [ -n "$NAME" ] || { echo "$HOME_DIR is not a game: its Cargo.toml names no package"; exit 64; }
    T=$HOME_DIR/target; mkdir -p "$T"
    # The engine the game is built with is this checkout. Its Cargo.toml may ask for the
    # engine by git tag: that tag must not be newer than what is here.
    HAVE=$(toml Cargo.toml workspace.package version)
    WANT=$(sed -n 's/^bevy_ps2 *=.*[{, ]tag *= *"v\{0,1\}\([0-9][0-9.]*\)".*/\1/p' "$HOME_DIR/Cargo.toml" | head -n 1)
    if [ -n "$WANT" ] && [ "$WANT" != "$HAVE" ]; then
        if [ "$(printf '%s\n' "$WANT" "$HAVE" | sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1)" = "$WANT" ]; then
            echo "this engine ($ENGINE) is version $HAVE, older than the $WANT that $NAME asks for in its Cargo.toml:"
            echo "update this checkout (git pull, or git checkout v$WANT), or point BEVY_PS2_HOME at a newer one"
            exit 64
        fi
        echo "note: $NAME asks for bevy-ps2 $WANT and is built with $HAVE ($ENGINE)"
    fi
    # Cargo settings for a game outside the workspace, written into its target/: the
    # engine's crates come from this checkout (in place of the git repository the game's
    # Cargo.toml names), Bevy's patched crates are the engine's, and the build profiles
    # are the workspace's.
    {
        for crate in crates/*/; do
            crate=$(basename "$crate")
            url=$(sed -n "s/^$crate *= *{.*git *= *\"\([^\"]*\)\".*/\1/p" "$HOME_DIR/Cargo.toml" | head -n 1)
            [ -z "$url" ] || printf 'patch."%s".%s = { path = "%s" }\n' "$url" "$crate" "$ENGINE/crates/$crate"
        done
        # Bevy crates the engine patches (patches/<crate>, see its PATCH.md): a dependency's
        # own [patch] does not reach the game that uses it, so the game gets them here.
        for crate in patches/*/; do
            [ -f "$crate/Cargo.toml" ] || continue
            printf 'patch.crates-io.%s = { path = "%s" }\n' "$(basename "$crate")" "$ENGINE/${crate%/}"
        done
        awk '/^\[/ { on = /^\[profile\./ } on' Cargo.toml
    } > "$T/bevy-ps2.toml"
    FLAGS=(--manifest-path "$HOME_DIR/Cargo.toml" --target-dir "$T" --config "$T/bevy-ps2.toml")
    DESCRIBE=(--manifest-path "$HOME_DIR/Cargo.toml" --config "$T/bevy-ps2.toml")
fi
[ $PROFILE = release ] && FLAGS+=(--release)
[ -z "$FEATURES" ] || FLAGS+=(--features "$FEATURES")
# Paths in what a build makes (panic messages, debug data) are the builder's own: their
# home folder and user name would go wherever a program goes. rustc writes them under
# neutral names instead, which also makes a program the same size on every machine.
# When several match, rustc takes the last, so the most particular come last.
REMAP=("$HOME=/home"
       "${CARGO_HOME:-$HOME/.cargo}=/cargo"
       "$(rustc --print sysroot)=/rustc"
       "$ENGINE=/bevy-ps2")
[ -z "$OWN" ] || REMAP+=("$HOME_DIR=/game")
# Hands cargo the remapping and any other flags for rustc, spaces in paths included.
rustflags() {
    local flags=() prefix
    for prefix in "${REMAP[@]}"; do flags+=("--remap-path-prefix=$prefix"); done
    flags+=("$@")
    CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f'; echo "${flags[*]}")
    export CARGO_ENCODED_RUSTFLAGS
}
# The game's list of properties and kinds, assets/properties.json: what its Rust code
# registers, joined with the engine's table (tools/props.py). The game is built for this
# machine with bevy_ps2's `describe` feature into a target folder of its own (so that
# the feature does not make the ordinary builds compile the engine again) and run once:
# it writes its registrations and ends. Skipped when nothing it depends on has changed
# since the last time, and for a game that registers nothing.
#   props_step [force]
props_step() {
    local force=${1:-} out=$HOME_DIR/assets/properties.json work=$T/describe/lists sum sources
    if [ -z "$force" ]; then
        grep -rqsE 'add_kind|\.kind\(|\.property(_with|_object|_objects|_default)?(::<|\()|\.describe(_kind)?\(' "$HOME_DIR/src" || return 0
    fi
    if ! grep -q '^bevy_ps2[ .=]' "$HOME_DIR/Cargo.toml"; then
        [ -z "$force" ] || echo "props: $NAME does not use bevy_ps2: it has no properties to list"
        return 0
    fi
    sources=$(find "$HOME_DIR/src" -name '*.rs' | sort)
    sum=$(cat $sources "$HOME_DIR/Cargo.toml" crates/bevy_ps2/src/fields.rs crates/bevy_ps2/src/properties.rs \
        crates/bevy_ps2/src/kinds.rs crates/bevy_ps2/src/describe.rs tools/engine-properties.json tools/props.py | cksum)
    [ -n "$force" ] || [ ! -f "$out" ] || [ "$(cat "$work/$NAME.stamp" 2>/dev/null)" != "$sum" ] || return 0
    mkdir -p "$work"; rm -f "$work/$NAME.json"
    rustflags
    if cargo build "${DESCRIBE[@]}" --features bevy_ps2/describe --target-dir "$T/describe" &&
        PS2_PROPS=$work/$NAME.json PS2_FAST=1 "$T/describe/debug/$NAME" > "$work/$NAME.log" 2>&1 && [ -f "$work/$NAME.json" ]; then
        python3 -I tools/props.py merge "$work/$NAME.json" "$out" --game="$NAME" && echo "$sum" > "$work/$NAME.stamp"
    else
        echo "props: WARNING: could not list $NAME's properties and kinds: the game did not build or run on this machine"
        echo "props: WARNING: (see above, and $work/$NAME.log). $out is left as it was and may be out of date:"
        echo "props: WARNING: the converter's checks and the Blender add-on go by that file."
        [ -z "$force" ] || exit 1
    fi
}
if [ "$PROPS" = only ]; then props_step force; exit 0; fi
[ -z "$PROPS" ] || props_step
# The game's asset files, converted for the console, land in target/assets/<game>/.
# (`unknown_kind = "warn"` under [package.metadata.ps2]: an object whose `Kind` the game
# does not have is a warning and not the end of the build.)
ASSETS=$T/assets/$NAME
UNKNOWN_KIND=$(toml "$HOME_DIR/Cargo.toml" 'package\.metadata\.ps2' unknown_kind)
python3 tools/assets.py "$HOME_DIR/assets" "$ASSETS" ${UNKNOWN_KIND:+--unknown-kind="$UNKNOWN_KIND"}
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
# More memory than a PS2 has, for experiments on a PC and the web: `ram_mb = 64` and
# `vram_mb = 8` under [package.metadata.ps2] in the game's Cargo.toml (docs/PLATFORMS.md).
RAM_MB=$(tomln "$HOME_DIR/Cargo.toml" 'package\.metadata\.ps2' ram_mb)
VRAM_MB=$(tomln "$HOME_DIR/Cargo.toml" 'package\.metadata\.ps2' vram_mb)
# How many frames the web test runs before it gives up: `test_frames = 6000` under
# [package.metadata.ps2], for a game whose self-test plays longer than the 3000 frames
# tools/web-test.mjs gives by default. PS2_TEST_FRAMES in the environment wins.
TEST_FRAMES=$(tomln "$HOME_DIR/Cargo.toml" 'package\.metadata\.ps2' test_frames)
# What the build holds, against a PS2's budgets. It only informs: it never fails a build.
#   report [--elf=<file> | --wasm=<file>]
report() { python3 -I tools/build-report.py "$ASSETS" --name="$NAME" $REPORT "$@" || true; }

case $PLATFORM in
ps2)
    # 1. Rust → static library for the PS2's CPU. 2. PS2 toolchain links it with PS2SDK.
    # 3. Patch float compares, reject instructions the PS2 lacks. 4. Check the size budget.
    # (--crate-type: a static library only, so link-time optimisation can drop unused code.)
    IMAGE=${PS2DEV_IMAGE:-ps2dev-local}
    [ -z "$RAM_MB$VRAM_MB" ] || echo "note: ram_mb and vram_mb in $NAME's Cargo.toml are for the PC and the web; the console build has a PS2's 32 MB of RAM and 4 MB of video memory"
    command -v docker > /dev/null || { echo "Docker is not installed: the PS2 link step runs in a Docker image (see docs/getting-started.md)"; exit 69; }
    docker image inspect "$IMAGE" > /dev/null 2>&1 ||
        { echo "the Docker image $IMAGE with the PS2 toolchain is missing: build it once with  docker build -t ps2dev-local $ENGINE/docker/"; exit 69; }
    rustflags --cfg crossbeam_no_atomic
    OUT=$T/ps2/$PROFILE; mkdir -p "$OUT"
    ELF=$OUT/$NAME.elf
    # Builds the game in one compiler setting into $ELF. The setting's file goes to cargo
    # after any other --config, so it has the last word on [profile.release].
    #   build_ps2 <setting>
    build_ps2() {
        local setting=()
        [ "$1" = default ] || setting=(--config "$ENGINE/tools/build-settings/$1.toml")
        cargo rustc "${FLAGS[@]}" "${setting[@]}" --lib --crate-type staticlib --target ps2-ee.json \
            -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem
        # Remove the last build's program first: if linking fails, there must be nothing to
        # mistake for the new one.
        rm -f "${ELF:?}"
        # The toolchain sees this checkout as /src. A game outside it builds into a target/
        # of its own, which the toolchain sees as /out; the checkout is then only read.
        if [ -z "$OWN" ]; then MOUNT=(-v "$PWD":/src -w /src); LINK_T=target
        else MOUNT=(-v "$PWD":/src:ro -v "$T":/out -w /out); LINK_T=/out; fi
        docker run --rm -u "$(id -u):$(id -g)" "${MOUNT[@]}" "$IMAGE" \
            make -s -f /src/tools/link.mk T="$LINK_T" NAME="$NAME" LIB="$LIB" PROFILE="$PROFILE" 2>&1 |
            grep -v "linking abicalls files with non-abicalls" || true
        [ -f "$ELF" ] || { echo "link failed"; exit 1; }
        python3 -I tools/r5900-fixup.py "$ELF"
    }
    if [ "$OPT" = all ]; then
        # Every setting in turn, each program kept under its setting's name; the sizes and
        # (with --test) the results as a table at the end. One over the budget is noted in
        # the table, and the others are still built.
        ROWS=(); FAILED=
        for setting in $SETTINGS; do
            echo "== $NAME, build setting $setting"
            build_ps2 $setting
            over=; line=$(python3 -I tools/elf-size.py "$ELF" 2>&1) || { over=1; FAILED=1; }
            echo "$line"
            cp "$ELF" "$OUT/$NAME-$setting.elf"
            ROWS+=("$setting $(echo "$line" | sed -n 's/.* uses \([0-9]*\) KiB.*/\1/p') ${over:-0}")
        done
        cp "$OUT/$NAME-default.elf" "$ELF"
    else
        build_ps2 $OPT
        python3 -I tools/elf-size.py "$ELF"
    fi
    report --elf="$ELF"
    assets_to "$OUT"                    # ps2client serves host: from the ELF's folder
    # The console's sound driver, loaded by games that use sound (part of PS2SDK, LGPL).
    [ -f "$OUT/audsrv.irx" ] || docker run --rm "$IMAGE" cat /usr/local/ps2dev/ps2sdk/iop/irx/audsrv.irx > "$OUT/audsrv.irx"
    if [ "$OPT" = all ]; then
        # With --test, each program on the console in turn (its log beside it, as
        # <game>-<setting>.elf.log); then the table.
        RESULTS=()
        for row in "${ROWS[@]}"; do
            set -- $row
            result=
            if [ $ACTION = test ]; then
                echo "== $NAME-$1.elf on the console (build setting $1)"
                tools/ps2-test "$OUT/$NAME-$1.elf" self-play && result=PASS || { result="FAIL status=$?"; FAILED=1; }
            fi
            RESULTS+=("$result")
        done
        echo
        echo "$NAME in every build setting (programs in $OUT/; $NAME.elf is the default one):"
        {
            printf '  %-18s %-28s %6s  %-11s %s\n' setting program KiB "vs default" "$([ $ACTION = test ] && echo test)"
            i=0
            for row in "${ROWS[@]}"; do
                set -- $row
                if [ $1 = default ]; then base=$2; change=
                else change=$(awk -v a=$2 -v b=$base 'BEGIN { printf "%+.0f %%", (a - b) * 100 / b }'); fi
                [ $3 = 0 ] || change="$change, over the budget"
                printf '  %-18s %-28s %6s  %-11s %s\n' $1 "$NAME-$1.elf" $2 "$change" "${RESULTS[$i]}"
                i=$((i + 1))
            done
        } | sed 's/ *$//'
        [ -z "$FAILED" ] || exit 1
        exit 0
    fi
    case $ACTION in
        build) [ "$OPT" = default ] && echo "built $ELF" || echo "built $ELF (build setting $OPT)" ;;
        test)  tools/ps2-test "$ELF" self-play ;;
        run)   tools/ps2-test -t 5 "$ELF" || true ;;   # start it and leave it running
        iso)   # The game's ID: `id = "SLUS_990.42"` under [package.metadata.ps2] in its Cargo.toml.
               ID=$(toml "$HOME_DIR/Cargo.toml" 'package\.metadata\.ps2' id)
               tools/make-iso.sh "$ELF" "$ASSETS" "$OUT/$NAME.iso" $ID ;;
    esac ;;
pc)
    # --run: in a window, with the keyboard and sound (the `window` feature of bevy_ps2,
    # for games that use that crate). Tests and plain builds stay without it.
    [ $ACTION = run ] && grep -q '^bevy_ps2[ .=]' "$HOME_DIR/Cargo.toml" && FLAGS+=(--features bevy_ps2/window)
    rustflags
    cargo build "${FLAGS[@]}"
    BIN=$T/$PROFILE/$NAME
    report
    # The game's own memory sizes, unless the environment already names some.
    [ -z "$RAM_MB" ] || export PS2_RAM_MB="${PS2_RAM_MB-$RAM_MB}"
    [ -z "$VRAM_MB" ] || export PS2_VRAM_MB="${PS2_VRAM_MB-$VRAM_MB}"
    case $ACTION in
        build) echo "built $BIN" ;;
        test)  tools/pc-test "$BIN" "$ASSETS" ;;
        run)   RUN=$T/pc/$PROFILE/$NAME; mkdir -p "$RUN"; assets_to "$RUN"
               BIN=$(cd "$(dirname "$BIN")" && pwd)/$NAME
               (cd "$RUN" && "$BIN") ;;
    esac ;;
web)
    # Stack as small as the PS2's. The memory limit is the allocator's, the same number as
    # on the console unless the page's address raises it with ?ram=<MB>; the cap here only
    # keeps a runaway program from taking the browser's memory.
    rustflags -C link-arg=-zstack-size=131072 -C link-arg=--max-memory=1073741824
    cargo rustc "${FLAGS[@]}" --lib --crate-type cdylib --target wasm32-unknown-unknown
    OUT=$T/web/$PROFILE; mkdir -p "$OUT"
    cp "$T/wasm32-unknown-unknown/$PROFILE/$LIB.wasm" "$OUT/$NAME.wasm"
    cp web/index.html web/ps2.js web/player.js "$OUT/"
    assets_to "$OUT"
    report --wasm="$OUT/$NAME.wasm"
    # The page and the test runner load the files named here before starting the game.
    python3 -I -c 'import json,os,sys; d=sys.argv[1]; print(json.dumps(sorted(os.path.relpath(os.path.join(r,f),d).replace(os.sep,"/") for r,_,fs in os.walk(d) for f in fs)))' "$ASSETS" > "$OUT/$NAME.files.json"
    # The game's own memory sizes: what the page and the test runner start it with, unless
    # the page's address (?ram=, ?vram=) or the test's environment says otherwise.
    echo "{\"ram_mb\": ${RAM_MB:-0}, \"vram_mb\": ${VRAM_MB:-0}}" > "$OUT/$NAME.memory.json"
    case $ACTION in
        build) echo "built $OUT/$NAME.wasm" ;;
        test)  [ -z "$TEST_FRAMES" ] || export PS2_TEST_FRAMES="${PS2_TEST_FRAMES-$TEST_FRAMES}"
               node tools/web-test.mjs "$OUT/$NAME.wasm" ;;
        run)   echo "open http://localhost:8000/?game=$NAME   (Ctrl-C to stop)"
               python3 -m http.server 8000 --bind 0.0.0.0 --directory "$OUT" ;;
    esac ;;
*) usage ;;
esac
