#!/usr/bin/env python3
"""Make a linked ELF safe for the PS2's CPU (R5900). Usage: r5900-fixup.py <file.elf>

1. Float compares. The PS2's FPU has only four compares (c.f, c.eq, c.lt, c.le). The
   compiler can emit the "unordered" variants (c.ult, c.ule, ...), which crash on the
   console. The PS2 has no NaN, so "unordered" never happens and each variant means the
   same as its ordered twin; we rewrite the instruction in place.
2. Check. After that, any instruction the R5900 lacks is an error: double-precision FPU
   maths, 64-bit multiply/divide (dmult, ddiv, ...), ll/sc atomics.

The FPU part follows the fixup in the MIT-licensed ps2-rust project (see NOTICE.md).
"""
import struct, sys

FPU_S_OK = {0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x16, 0x18, 0x19, 0x1A, 0x1C, 0x1D,
            0x1E, 0x1F, 0x24, 0x28, 0x29, 0x30, 0x32, 0x34, 0x36}   # single-precision functions the R5900 has
SPECIAL_BAD = {0x1C: "dmult", 0x1D: "dmultu", 0x1E: "ddiv", 0x1F: "ddivu"}
OPCODE_BAD = {0x30: "ll", 0x38: "sc", 0x34: "lld", 0x3C: "scd"}


def main(path):
    img = bytearray(open(path, "rb").read())
    if img[:6] != b"\x7fELF\x01\x01":
        sys.exit(f"{path}: not a 32-bit little-endian ELF")
    shoff, = struct.unpack_from("<I", img, 0x20)
    shentsize, shnum = struct.unpack_from("<HH", img, 0x2E)
    fixed, bad = 0, []
    for i in range(shnum):
        _, kind, flags, addr, off, size = struct.unpack_from("<6I", img, shoff + i * shentsize)
        if kind != 1 or not flags & 0x4:          # only executable code sections
            continue
        for o in range(off, off + size - size % 4, 4):
            w, = struct.unpack_from("<I", img, o)
            op, where = w >> 26, addr + o - off
            if op == 0x11:                        # FPU (COP1)
                fmt, funct = (w >> 21) & 0x1F, w & 0x3F
                if fmt == 0x10:                   # single precision
                    if funct in FPU_S_OK:
                        continue
                    if funct >= 0x30 and (w >> 6) & 0x1F == 0:      # unsupported compare → ordered twin
                        struct.pack_into("<I", img, o, (w & ~0x3F) | (funct & 0x36))
                        fixed += 1
                    else:
                        bad.append((where, w, "FPU op not on R5900"))
                elif fmt == 0x14 and funct != 0x20:
                    bad.append((where, w, "FPU int conversion not on R5900"))
                elif fmt in (0x11, 0x15):
                    bad.append((where, w, "double-precision FPU"))
            elif op == 0 and (w & 0x3F) in SPECIAL_BAD and (w >> 6) & 0x3FF == 0:
                bad.append((where, w, SPECIAL_BAD[w & 0x3F]))
            elif op in OPCODE_BAD:
                bad.append((where, w, OPCODE_BAD[op]))
    if bad:
        for where, w, why in bad[:20]:
            print(f"  {where:#010x}: {w:#010x}  {why}")
        sys.exit(f"r5900-fixup: {len(bad)} instruction(s) the PS2 cannot run in {path}")
    if fixed:
        open(path, "wb").write(img)
    print(f"r5900-fixup: {fixed} float compare(s) rewritten, no forbidden instructions")


if __name__ == "__main__":
    main(sys.argv[1])
