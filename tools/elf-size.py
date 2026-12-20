#!/usr/bin/env python3
"""Checks a PS2 program against the memory budget. Usage: elf-size.py <file.elf>

A PS2 has 32 MiB: 1 MiB kernel + up to 4 MiB program + 1 MiB stack and margin + 26 MiB heap
(see crates/ps2-rt/src/heap.rs). The PC and web builds enforce the heap part; this enforces
the program part, which only exists on the console.
"""
import struct, sys

LIMIT = 4 * 1024 * 1024


def program_size(path):
    """Bytes of RAM the program in an ELF file takes once loaded (tools/build-report.py
    asks too)."""
    img = open(path, "rb").read()
    phoff, = struct.unpack_from("<I", img, 0x1C)
    phentsize, phnum = struct.unpack_from("<HH", img, 0x2A)
    size = 0
    for i in range(phnum):
        kind, _, _, _, _, memsz = struct.unpack_from("<6I", img, phoff + i * phentsize)
        if kind == 1:                       # loadable segment: code, data and zeroed data
            size += memsz
    return size


if __name__ == "__main__":
    size = program_size(sys.argv[1])
    print(f"elf-size: program uses {size / 1024:.0f} KiB of RAM (budget {LIMIT // 1024} KiB)")
    if size > LIMIT:
        sys.exit("elf-size: the program is larger than the PS2 memory budget allows")
