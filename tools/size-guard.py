#!/usr/bin/env python3
"""Fails when a program has grown past its recorded size.

    tools/size-guard.py web [--build]     the .wasm files in target/web/release/
    tools/size-guard.py ps2               the .elf files in target/ps2/release/
    tools/size-guard.py <platform> --record   write down the sizes as they are now

A game must not get larger because the engine can do something the game does not use.
Nothing else checks that: the 4 MiB budget (tools/elf-size.py) only fails once a
program is over it, long after the growth began. So three programs have their sizes
written down in tools/size-guard.txt, and this fails when one is larger than its figure
by more than its margin:

    hello   no Bevy, no plugin: the runtime alone. If only this grows, look in ps2-rt.
    quads   the smallest game with the plugin. If this grows and hello does not, the
            plugin (or Bevy) has put something into every game.
    rally   a 3D game with a level from Blender. If only this grows, the scene loader
            or the 3D renderer has.

`web` is what CI's web job checks, since those sizes can be measured on any machine;
--build builds the three first (`./x web <name> --release`). `ps2` is the real thing,
the bytes of RAM the console program takes (as tools/elf-size.py counts them), checked
in CI's PS2 job for every figure that has been recorded.

When a figure is out of date. Larger on purpose (the game itself changed, or every game
really does need the new code): say why in the commit, then record. Smaller: record
too, so the guard stays tight; this prints a note and does not fail. To record, build
the three for the platform (`./x web <name> --release`, or `./x ps2 <name> --release`
on a machine with the toolchain) and run this with --record. docs/performance.md says
how to find out what the bytes are.
"""
import importlib.util, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
TABLE = os.path.join(HERE, "size-guard.txt")
NAMES = ["hello", "quads", "rally"]
# How far over its figure a program may be, in bytes, when the figure is first recorded:
# room for the differences between two machines' builds (the paths in panic messages),
# and less than the smallest thing worth catching (one more system is 8 KB or more).
MARGIN = {"hello": 2048, "quads": 6144, "rally": 6144}


def size(platform, name):
    """The program's size in bytes, or None if it has not been built."""
    if platform == "web":
        path = os.path.join(ROOT, "target", "web", "release", name + ".wasm")
        return os.path.getsize(path) if os.path.exists(path) else None
    path = os.path.join(ROOT, "target", "ps2", "release", name + ".elf")
    if not os.path.exists(path):
        return None
    spec = importlib.util.spec_from_file_location("elf_size", os.path.join(HERE, "elf-size.py"))
    elf_size = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(elf_size)
    return elf_size.program_size(path)


def read_table():
    """The lines of the table, and {(platform, name): (bytes, margin)}."""
    lines, figures = [], {}
    if os.path.exists(TABLE):
        lines = open(TABLE).read().splitlines()
    for line in lines:
        fields = line.split("#")[0].split()
        if len(fields) == 4:
            figures[(fields[0], fields[1])] = (int(fields[2]), int(fields[3]))
    return lines, figures


def record(platform):
    lines, figures = read_table()
    kept = [l for l in lines if l.split("#")[0].split()[:1] != [platform]]
    for name in NAMES:
        now = size(platform, name)
        if now is None:
            sys.exit(f"size-guard: {name} is not built for {platform}: ./x {platform} {name} --release")
        margin = figures.get((platform, name), (0, MARGIN[name]))[1]
        kept.append(f"{platform} {name} {now} {margin}")
        print(f"size-guard: recorded {platform} {name}: {now} bytes")
    open(TABLE, "w").write("\n".join(kept) + "\n")


def check(platform):
    _, figures = read_table()
    failed = False
    for name in NAMES:
        if (platform, name) not in figures:
            print(f"size-guard: {platform} {name}: no figure recorded yet (see {os.path.relpath(TABLE, ROOT)})")
            continue
        was, margin = figures[(platform, name)]
        now = size(platform, name)
        if now is None:
            sys.exit(f"size-guard: {name} is not built for {platform}: ./x {platform} {name} --release")
        change = now - was
        line = f"size-guard: {platform} {name}: {now} bytes, recorded {was} ({change:+d}, margin {margin})"
        if change > margin:
            failed = True
            print(line + "  TOO LARGE")
        elif change < -margin:
            print(line + "  smaller: record the new figure (--record)")
        else:
            print(line)
    if failed:
        sys.exit("size-guard: a program has grown past its recorded size. If hello did not grow and quads "
                 "did, something new is part of every game: see docs/performance.md, \"What a game pays "
                 "for what it does not use\". If the growth is meant, record the new figure (--record).")


if __name__ == "__main__":
    args = sys.argv[1:]
    if not args or args[0] not in ("web", "ps2"):
        sys.exit(__doc__)
    platform = args[0]
    if "--build" in args:
        for name in NAMES:
            subprocess.run([os.path.join(ROOT, "x"), platform, name, "--release"], check=True,
                           stdout=subprocess.DEVNULL)
    record(platform) if "--record" in args else check(platform)
