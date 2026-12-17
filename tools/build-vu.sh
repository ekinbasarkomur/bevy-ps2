#!/bin/bash
# Assembles the VU1 programs in crates/ps2-gs/vu/*.vsm into *.bin (raw instructions).
# The .bin files are committed, so only people who change a .vsm need to run this.
# Needs the PS2 toolchain's Docker image (dvp-as).
set -e
cd "$(dirname "$0")/.."
for source in crates/ps2-gs/vu/*.vsm; do
    out=${source%.vsm}
    docker run --rm -u "$(id -u):$(id -g)" -v "$PWD":/src -w /src "${PS2DEV_IMAGE:-ps2dev-local}" sh -c "
        dvp-as -o $out.o $source &&
        mips64r5900el-ps2-elf-objcopy -O binary -j .vutext $out.o $out.bin && rm $out.o"
    echo "$out.bin: $(($(stat -c %s "$out.bin") / 8)) instructions"
done
