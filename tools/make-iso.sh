#!/bin/bash
# Builds a bootable PS2 disc image from a program and its asset files.
#
#   tools/make-iso.sh <program.elf> <assets-folder-or-nothing> <out.iso> [game-id]
#
# The image holds SYSTEM.CNF (which tells the console what to start), the program under the
# game's ID, the sound driver, and every asset file. A disc's file names are short (8
# characters, a dot, 3 more) and flat, so each asset is stored under a name worked out from
# its path: eight hex digits of a checksum, plus its extension. `ps2_rt::fs::asset` works
# out the same name when the game runs from a disc. Loaders such as OPL start the image
# like any game.
# Homebrew IDs here use the range SLUS_990.xx. Needs the PS2 toolchain's Docker image (xorriso).
set -e
ELF=$(realpath "$1"); ASSETS=${2:-}; ISO=$3; ID=${4:-SLUS_990.10}
ROOT=$(mktemp -d "$(dirname "$ELF")/iso.XXXXXX"); trap 'rm -rf "$ROOT"' EXIT
cp "$ELF" "$ROOT/$ID"
printf 'BOOT2 = cdrom0:\\%s;1\r\nVER = 1.00\r\nVMODE = PAL\r\n' "$ID" > "$ROOT/SYSTEM.CNF"
[ -f "$(dirname "$ELF")/audsrv.irx" ] && cp "$(dirname "$ELF")/audsrv.irx" "$ROOT/AUDSRV.IRX"
if [ -d "$ASSETS" ]; then
    # FNV-1a (32-bit) of the lower-case path, as in crates/ps2-rt/src/fs.rs (`disc_name`).
    python3 -I - "$ASSETS" "$ROOT" <<'PY'
import os, shutil, sys
source, root = sys.argv[1], sys.argv[2]
seen = {}
for folder, _, names in os.walk(source):
    for name in names:
        relative = os.path.relpath(os.path.join(folder, name), source).replace(os.sep, "/")
        value = 0x811C9DC5
        for byte in relative.lower().encode():
            value = ((value ^ byte) * 0x01000193) & 0xFFFFFFFF
        extension = "".join(c for c in os.path.splitext(name)[1][1:4].upper() if c.isalnum())
        short = f"{value:08X}" + (f".{extension}" if extension else "")
        if short in seen:
            sys.exit(f"make-iso: {relative} and {seen[short]} get the same disc name; rename one of them")
        seen[short] = relative
        shutil.copy(os.path.join(folder, name), os.path.join(root, short))
PY
fi
mkdir -p "$(dirname "$ISO")"; ISO=$(realpath "$ISO")
docker run --rm -u "$(id -u):$(id -g)" -v "$ROOT":/root_dir -v "$(dirname "$ISO")":/out "${PS2DEV_IMAGE:-ps2dev-local}" \
    xorriso -as mkisofs -quiet -V "$(echo "$ID" | tr -d '._')" -sysid PLAYSTATION -l -o "/out/$(basename "$ISO")" /root_dir
echo "built $ISO ($(($(stat -c %s "$ISO") / 1024)) KiB, game ID $ID): $(ls "$ROOT" | tr '\n' ' ')"
