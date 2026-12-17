#!/bin/bash
# Builds a bootable PS2 disc image from a program and its asset files.
#
#   tools/make-iso.sh <program.elf> <assets-folder-or-nothing> <out.iso> [game-id]
#
# The image holds SYSTEM.CNF (which tells the console what to start), the program under the
# game's ID, the sound driver, and every asset file with an upper-case 8.3 name, which is
# how `ps2_rt::fs::asset` looks for it on a disc. Loaders such as OPL start it like any game.
# Homebrew IDs here use the range SLUS_990.xx. Needs the PS2 toolchain's Docker image (xorriso).
set -e
ELF=$(realpath "$1"); ASSETS=${2:-}; ISO=$3; ID=${4:-SLUS_990.10}
ROOT=$(mktemp -d "$(dirname "$ELF")/iso.XXXXXX"); trap 'rm -rf "$ROOT"' EXIT
cp "$ELF" "$ROOT/$ID"
printf 'BOOT2 = cdrom0:\\%s;1\r\nVER = 1.00\r\nVMODE = PAL\r\n' "$ID" > "$ROOT/SYSTEM.CNF"
[ -f "$(dirname "$ELF")/audsrv.irx" ] && cp "$(dirname "$ELF")/audsrv.irx" "$ROOT/AUDSRV.IRX"
if [ -d "$ASSETS" ]; then
    for file in "$ASSETS"/*; do
        name=$(basename "$file" | tr '[:lower:]' '[:upper:]')
        [[ $name =~ ^[A-Z0-9_]{1,8}(\.[A-Z0-9_]{1,3})?$ ]] || { echo "make-iso: '$(basename "$file")' is not an 8.3 name (8 characters, a dot, 3 more)"; exit 1; }
        cp "$file" "$ROOT/$name"
    done
fi
mkdir -p "$(dirname "$ISO")"; ISO=$(realpath "$ISO")
docker run --rm -u "$(id -u):$(id -g)" -v "$ROOT":/root_dir -v "$(dirname "$ISO")":/out "${PS2DEV_IMAGE:-ps2dev-local}" \
    xorriso -as mkisofs -quiet -V "$(echo "$ID" | tr -d '._')" -sysid PLAYSTATION -l -o "/out/$(basename "$ISO")" /root_dir
echo "built $ISO ($(($(stat -c %s "$ISO") / 1024)) KiB, game ID $ID): $(ls "$ROOT" | tr '\n' ' ')"
