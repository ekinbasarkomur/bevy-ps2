#!/usr/bin/env python3
"""Makes this example's two pictures: the same smooth gradient under two file names.

    assets/gradient.full.png       ".full" before the extension: the build keeps every colour
    assets/gradient-reduced.png    an ordinary name: the build reduces it to 255 colours

Both files hold exactly the same pixels; only the name differs. The build (tools/assets.py,
called by ./x) turns them into `gradient.qoi` and `gradient-reduced.qoi`, which are the
names the game asks for. (The two could not be called `gradient.full.png` and
`gradient.png`: both would become `gradient.qoi`.)

Everything is original and generated here with a small PNG writer, so nothing but Python is
needed. Run from anywhere: `python3 examples/fullcolour/make-assets.py`.
"""
import os, struct, zlib

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets")
os.makedirs(out, exist_ok=True)

# The picture's sides. src/lib.rs has the same number (SIDE) and the same formula (source).
SIDE = 128


def gradient(x, y):
    """Red grows to the right, green downwards, blue along the diagonal: every one of the
    128 x 128 pixels has its own colour, 16,384 in all."""
    return (x * 2, y * 2, x + y)


def png(width, height, pixel):
    """A PNG file (8-bit RGB) of `pixel(x, y) -> (r, g, b)`."""
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        for x in range(width):
            rows.extend(pixel(x, y))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


data = png(SIDE, SIDE, gradient)
colours = len({gradient(x, y) for y in range(SIDE) for x in range(SIDE)})
for name in ("gradient.full.png", "gradient-reduced.png"):
    open(os.path.join(out, name), "wb").write(data)
    print(f"{name}: {SIDE}x{SIDE}, {colours:,} colours, {len(data):,} bytes")
