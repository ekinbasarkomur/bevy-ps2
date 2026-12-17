#!/usr/bin/env python3
"""Make a linked ELF safe for the PS2's CPU (R5900). Usage: r5900-fixup.py <file.elf>

1. Float compares. The PS2's FPU has only four compares (c.f, c.eq, c.lt, c.le). The
   compiler can emit the "unordered" variants (c.ult, c.ule, ...), which crash on the
   console. The PS2 has no NaN, so "unordered" never happens and each variant means the
   same as its ordered twin; we rewrite the instruction in place.
2. Float arithmetic in place. The compiler does not trust the PS2's FPU (it is not quite
   IEEE) and turns every `a * b` on `f32` into a call to a routine named `__mulsf3`, and
   likewise for add, subtract and divide. `ps2-rt` defines those four routines as the one
   FPU instruction each, but a call still costs several times what the instruction does.
   Here every such call

       jal  __mulsf3
       <the instruction that rides along with the call>

   becomes

       <that instruction>
       mul.s $f0, $f12, $f13        (copied from the routine itself)

   which computes the same thing: the routine reads its two arguments where the call left
   them and leaves its result where the caller expects it. A call is left alone if the
   instruction riding along with it touches the return-address register, if some branch
   elsewhere lands on it, or if it sits in a very short loop: the R5900 has a fault that
   makes loops of six instructions or fewer misbehave, which the compiler avoids, and a
   loop that contained a call was never such a loop until the call is taken out.
3. Check. After that, any instruction the R5900 lacks is an error: double-precision FPU
   maths, 64-bit multiply/divide (dmult, ddiv, ...), ll/sc atomics.

The FPU part follows the fixup in the MIT-licensed ps2-rust project (see NOTICE.md).
"""
import struct, sys

FPU_S_OK = {0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x16, 0x18, 0x19, 0x1A, 0x1C, 0x1D,
            0x1E, 0x1F, 0x24, 0x28, 0x29, 0x30, 0x32, 0x34, 0x36}   # single-precision functions the R5900 has
SPECIAL_BAD = {0x1C: "dmult", 0x1D: "dmultu", 0x1E: "ddiv", 0x1F: "ddivu"}
OPCODE_BAD = {0x30: "ll", 0x38: "sc", 0x34: "lld", 0x3C: "scd"}


FLOAT_ROUTINES = ("__addsf3", "__subsf3", "__mulsf3", "__divsf3")


def symbols(img, shoff, shentsize, shnum):
    """Addresses of the named routines, from the ELF's symbol table."""
    found = {}
    for i in range(shnum):
        _, kind, _, _, off, size, link, _, _, entsize = struct.unpack_from("<10I", img, shoff + i * shentsize)
        if kind != 2 or not entsize:  # SHT_SYMTAB
            continue
        stroff = struct.unpack_from("<10I", img, shoff + link * shentsize)[4]
        for o in range(off, off + size, entsize):
            name, value = struct.unpack_from("<II", img, o)
            end = img.index(b"\0", stroff + name)
            text = img[stroff + name : end].decode("ascii", "replace")
            if text in FLOAT_ROUTINES:
                found[text] = value
    return found


def inline_float_calls(img, sections, routines, data_words):
    """Replaces calls to the four float routines by the instruction each one consists of."""
    def word(address):
        for addr, off, size in sections:
            if addr <= address < addr + size:
                return struct.unpack_from("<I", img, off + address - addr)[0]
        return None

    # What each routine does: its first instruction must be the single-precision add, sub,
    # mul or div into $f0, and its second "jr $ra" (anything else: leave the calls alone).
    op_for = {}
    for name, address in routines.items():
        first, second, third = word(address), word(address + 4), word(address + 8)
        plain = first is not None and first >> 26 == 0x11 and (first >> 21) & 0x1F == 0x10
        # Exactly: the operation into $f0, "jr $ra", and nothing riding along with the return.
        if plain and first & 0x3F <= 3 and (first >> 6) & 0x1F == 0 and second == 0x03E00008 and third == 0:
            op_for[address] = first
    if not op_for:
        return 0
    # Every address some branch or jump can land on.
    landings = set()
    short_loops = []  # (first address, last address) of loops of eight instructions or fewer
    for addr, off, size in sections:
        for o in range(off, off + size - size % 4, 4):
            w, = struct.unpack_from("<I", img, o)
            op, pc = w >> 26, addr + o - off
            if op in (2, 3):
                landings.add((pc + 4) & 0xF0000000 | (w & 0x03FFFFFF) << 2)
            elif op in (1, 4, 5, 6, 7, 0x14, 0x15, 0x16, 0x17) or (op in (0x10, 0x11, 0x12) and (w >> 21) & 0x1F == 8):
                offset = (w & 0xFFFF) - (0x10000 if w & 0x8000 else 0)
                landings.add(pc + 4 + offset * 4)
                if -8 <= offset < 0:
                    short_loops.append((pc + 4 + offset * 4, pc + 4))
    done = 0
    for addr, off, size in sections:
        for o in range(off, off + size - size % 4 - 4, 4):
            w, = struct.unpack_from("<I", img, o)
            pc = addr + o - off
            if w >> 26 != 3:  # jal
                continue
            target = (pc + 4) & 0xF0000000 | (w & 0x03FFFFFF) << 2
            # Leave the call alone if anything can land on the instruction riding along
            # with it: a branch, or an address kept in data (a jump table).
            if target not in op_for or pc + 4 in landings or pc + 4 in data_words:
                continue
            # ... or if the call itself rides along with a branch or jump before it.
            before, = struct.unpack_from("<I", img, o - 4) if o > off else (0,)
            bop = before >> 26
            if bop in (1, 2, 3, 4, 5, 6, 7, 0x14, 0x15, 0x16, 0x17) or (bop == 0 and before & 0x3F in (8, 9)):
                continue
            if any(first <= pc <= last for first, last in short_loops):
                continue
            rider, = struct.unpack_from("<I", img, o + 4)
            # The rider must not be a jump or branch (it never is, after a call), and must
            # not use the return-address register, which the call would have set first.
            rop = rider >> 26
            fields = ((rider >> 21) & 0x1F, (rider >> 16) & 0x1F, (rider >> 11) & 0x1F)
            is_flow = rop in (1, 2, 3, 4, 5, 6, 7, 0x14, 0x15, 0x16, 0x17) or (rop == 0 and rider & 0x3F in (8, 9))
            touches_ra = rop not in (0x11, 0x31, 0x39) and 31 in (fields if rop == 0 else fields[:2])
            if is_flow or touches_ra:
                continue
            struct.pack_into("<II", img, o, rider, op_for[target])
            done += 1
    return done


def main(path):
    img = bytearray(open(path, "rb").read())
    if img[:6] != b"\x7fELF\x01\x01":
        sys.exit(f"{path}: not a 32-bit little-endian ELF")
    shoff, = struct.unpack_from("<I", img, 0x20)
    shentsize, shnum = struct.unpack_from("<HH", img, 0x2E)
    code, data_words = [], set()
    for i in range(shnum):
        _, kind, flags, addr, off, size = struct.unpack_from("<6I", img, shoff + i * shentsize)
        if kind == 1 and flags & 0x4:
            code.append((addr, off, size))
        elif kind == 1 and flags & 0x2:  # data that is loaded: may hold code addresses
            data_words.update(struct.unpack_from(f"<{size // 4}I", img, off))
    routines = symbols(img, shoff, shentsize, shnum)
    inlined = inline_float_calls(img, code, routines, data_words)
    if len(routines) < len(FLOAT_ROUTINES):
        print("r5900-fixup: note: this program has no float routines (or no symbol table): nothing to turn into FPU instructions")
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
    if fixed or inlined:
        open(path, "wb").write(img)
    print(f"r5900-fixup: {inlined} float call(s) turned into FPU instructions, {fixed} float compare(s) rewritten, no forbidden instructions")


if __name__ == "__main__":
    main(sys.argv[1])
