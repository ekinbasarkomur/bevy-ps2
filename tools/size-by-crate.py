#!/usr/bin/env python3
"""What a linked program is made of, by crate.

  size-by-crate.py <program.elf>                  size per crate: text, rodata, data, bss
  size-by-crate.py <before.elf> <after.elf>       the difference per crate, and the
                                                  largest differences by symbol
  options: --top N (symbols listed, default 30), --all (every crate, not only those
           above 1 KiB)

Reads the ELF's own symbol table: no toolchain needed, only Python's standard library.
Each symbol with a size goes to the crate its Rust name starts in (legacy `_ZN...` and
v0 `_R...` names; the crate hash is left out). Other symbols are PS2SDK's and the C
library's. What lies in a section outside every symbol (padding, tables the linker
makes) is listed as "(between symbols)". Symbol names are shown readable when a
`c++filt` that knows Rust names is found (macOS's and binutils' 2.36+ do).
"""
import re
import shutil
import struct
import subprocess
import sys
from collections import defaultdict

C_LIBRARY = "PS2SDK and C library"
BETWEEN = "(between symbols)"
KINDS = ("text", "rodata", "data", "bss")


def read_elf(path):
    """Returns (sections, symbols): sections as (name, kind, size) for those loaded into
    memory; symbols as (name, kind, size) for those with a size."""
    img = open(path, "rb").read()
    if img[:4] != b"\x7fELF":
        sys.exit(f"{path}: not an ELF file")
    wide = img[4] == 2
    end = "<" if img[5] == 1 else ">"
    if wide:
        shoff, = struct.unpack_from(end + "Q", img, 0x28)
        shentsize, shnum, shstrndx = struct.unpack_from(end + "HHH", img, 0x3A)
    else:
        shoff, = struct.unpack_from(end + "I", img, 0x20)
        shentsize, shnum, shstrndx = struct.unpack_from(end + "HHH", img, 0x2E)
    headers = []
    for i in range(shnum):
        at = shoff + i * shentsize
        if wide:
            name, kind, flags, _, offset, size, link = struct.unpack_from(end + "IIQQQQI", img, at)
        else:
            name, kind, flags, _, offset, size, link = struct.unpack_from(end + "IIIIIII", img, at)
        headers.append((name, kind, flags, offset, size, link))
    names_at = headers[shstrndx][3]

    def string(base, at):
        stop = img.index(b"\0", base + at)
        return img[base + at:stop].decode("utf-8", "replace")

    def kind_of(kind, flags):
        if not flags & 0x2:                 # not loaded into memory
            return None
        if kind == 8:                       # SHT_NOBITS: zeroed at start
            return "bss"
        if flags & 0x4:                     # executable
            return "text"
        if flags & 0x1:                     # writable
            return "data"
        return "rodata"

    sections = []
    for name, kind, flags, offset, size, link in headers:
        sections.append((string(names_at, name), kind_of(kind, flags), size))
    symbols = []
    for name, kind, flags, offset, size, link in headers:
        if kind != 2:                       # SHT_SYMTAB
            continue
        strings = headers[link][3]
        step = 24 if wide else 16
        for at in range(offset, offset + size, step):
            if wide:
                sname, info, _, shndx, _, ssize = struct.unpack_from(end + "IBBHQQ", img, at)
            else:
                sname, _, ssize, info, _, shndx = struct.unpack_from(end + "IIIBBH", img, at)
            if ssize == 0 or info & 0xF not in (1, 2) or not 0 < shndx < len(sections):
                continue                    # only objects and functions with a size
            section_kind = sections[shndx][1]
            if section_kind:
                symbols.append((string(strings, sname), section_kind, ssize))
    return sections, symbols


def v0_crate(name):
    """The crate a v0 name (`_R...`) starts in: past the tags that wrap a path (nested
    items, impls, generic arguments) to the first crate root."""
    i = 2
    while i < len(name) and name[i].isdigit():   # encoding version
        i += 1
    while i < len(name):
        tag = name[i]
        if tag == "N":
            i += 2                           # tag and namespace
        elif tag in "MX":
            i += 1
            if name[i:i + 1] == "s":
                i = name.index("_", i) + 1
        elif tag in "YI":
            i += 1
        elif tag == "C":
            i += 1
            if name[i:i + 1] == "s":
                i = name.index("_", i) + 1
            if name[i:i + 1] == "u":
                i += 1
            digits = re.match(r"\d+", name[i:])
            if not digits:
                break
            i += len(digits.group())
            if name[i:i + 1] == "_":
                i += 1
            return name[i:i + int(digits.group())]
        else:
            break
    # Something unusual (a type first, e.g. `<&T as Trait>`): the first crate named.
    found = re.search(r"C(?:s[0-9A-Za-z]*_)(\d+)_?", name)
    if found:
        start = found.end()
        return name[start:start + int(found.group(1))]
    return "(unknown Rust)"


def legacy_crate(name):
    """The crate a legacy name (`_ZN...`) starts in."""
    digits = re.match(r"_ZN(\d+)", name)
    if not digits:
        return "(unknown Rust)"
    start = digits.end()
    first = name[start:start + int(digits.group(1))]
    if first.startswith("_$LT$"):            # `<Type as Trait>::item`: the type's crate
        inner = first[5:]
        inner = re.sub(r"^(\$RF\$|\$BP\$|mut\$u20\$|\$u5b\$|\$LP\$)+", "", inner)
        return re.split(r"\.\.|\$", inner, maxsplit=1)[0] or "(unknown Rust)"
    return first


def crate_of(name):
    if name.startswith("_R"):
        return v0_crate(name)
    if name.startswith("_ZN"):
        return legacy_crate(name)
    return C_LIBRARY


def by_crate(path):
    sections, symbols = read_elf(path)
    table = defaultdict(lambda: dict.fromkeys(KINDS, 0))
    placed = dict.fromkeys(KINDS, 0)
    for name, kind, size in symbols:
        table[crate_of(name)][kind] += size
        placed[kind] += size
    for name, kind, size in sections:
        if kind:
            table[BETWEEN][kind] += size
    for kind in KINDS:                       # what no symbol accounts for
        table[BETWEEN][kind] -= placed[kind]
    return table, symbols


def total(row):
    return sum(row.values())


def kib(n):
    return f"{n / 1024:10.1f}"


def print_table(table, keep):
    print(f"{'crate':40} {'text':>10} {'rodata':>10} {'data':>10} {'bss':>10} {'total':>10}   KiB")
    rows = sorted(table.items(), key=lambda kv: -total(kv[1]))
    shown = {k: 0 for k in KINDS}
    for crate, row in rows:
        if keep(crate, row):
            print(f"{crate[:40]:40} " + " ".join(kib(row[k]) for k in KINDS) + " " + kib(total(row)))
            for k in KINDS:
                shown[k] += row[k]
    rest = {k: sum(row[k] for row in table.values()) - shown[k] for k in KINDS}
    if total(rest):
        print(f"{'(the other crates)':40} " + " ".join(kib(rest[k]) for k in KINDS) + " " + kib(total(rest)))
    whole = {k: sum(row[k] for row in table.values()) for k in KINDS}
    print(f"{'all':40} " + " ".join(kib(whole[k]) for k in KINDS) + " " + kib(total(whole)))


def readable(names):
    """Names for people: through c++filt if there is one that knows Rust names, with
    legacy hashes left out; else the raw names with crate hashes left out."""
    # LLVM numbers the copies it makes (`.llvm.123`, `.52`) differently in each build.
    names = sorted(names)
    plain = {n: re.sub(r"17h[0-9a-f]{16}E$", "E", re.sub(r"Cs[0-9A-Za-z]*_", "C", n)) for n in names}
    plain = {n: re.sub(r"(\.llvm)?\.\d+$", "", p) for n, p in plain.items()}
    tool = shutil.which("c++filt")
    if tool and names:
        try:
            out = subprocess.run([tool], input="\n".join(names), capture_output=True, text=True, check=True).stdout.split("\n")
            if len(out) >= len(names) and "::" in "".join(out):
                return {n: re.sub(r"( \((\.llvm)?\.\d+\))+$", "", re.sub(r"::h[0-9a-f]{16}", "", d)) for n, d in zip(names, out)}
        except (OSError, subprocess.CalledProcessError):
            pass
    return plain


def main():
    args = sys.argv[1:]
    top = 30
    every = "--all" in args
    if "--top" in args:
        at = args.index("--top")
        top = int(args[at + 1])
        del args[at:at + 2]
    args = [a for a in args if a != "--all"]
    if len(args) not in (1, 2):
        sys.exit(__doc__.strip().split("\n\n")[0])
    if len(args) == 1:
        table, _ = by_crate(args[0])
        print(args[0])
        print_table(table, lambda crate, row: every or total(row) >= 1024)
        return
    (before, before_symbols), (after, after_symbols) = by_crate(args[0]), by_crate(args[1])
    print(f"from {args[0]}\n  to {args[1]}   (after minus before)")
    diff = {}
    for crate in set(before) | set(after):
        a, b = before.get(crate, dict.fromkeys(KINDS, 0)), after.get(crate, dict.fromkeys(KINDS, 0))
        diff[crate] = {k: b[k] - a[k] for k in KINDS}
    print_table(diff, lambda crate, row: every or abs(total(row)) >= 1024)
    # Symbols by readable name (one name can stand for several copies: summed).
    names = readable(sorted({n for n, _, _ in before_symbols} | {n for n, _, _ in after_symbols}))
    sizes = defaultdict(int)
    for name, _, size in before_symbols:
        sizes[names[name]] -= size
    for name, _, size in after_symbols:
        sizes[names[name]] += size
    changed = sorted(((d, n) for n, d in sizes.items() if d), key=lambda dn: -abs(dn[0]))
    print(f"\nthe {min(top, len(changed))} largest differences by symbol (bytes; + only in or larger in the second)")
    for d, n in changed[:top]:
        print(f"{d:+9} {n[:200]}")


if __name__ == "__main__":
    main()
