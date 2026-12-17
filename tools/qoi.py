"""QOI image files in Python: just enough to write game assets.

`encode(width, height, pixels)` takes rows of (r, g, b, a) tuples (0..255 each) and returns
the bytes of a QOI file. Written from the public-domain specification (https://qoiformat.org);
the Rust decoder in crates/ps2-image reads what this writes.
"""
import struct


def encode(width, height, pixels):
    out = bytearray(b"qoif" + struct.pack(">II", width, height) + bytes([4, 0]))
    seen = [(0, 0, 0, 0)] * 64
    previous = (0, 0, 0, 255)
    run = 0
    for i, px in enumerate(pixels):
        if px == previous:
            run += 1
            if run == 62 or i == len(pixels) - 1:
                out.append(0xC0 | (run - 1))
                run = 0
            continue
        if run:
            out.append(0xC0 | (run - 1))
            run = 0
        r, g, b, a = px
        slot = (r * 3 + g * 5 + b * 7 + a * 11) % 64
        if seen[slot] == px:
            out.append(slot)
        elif a != previous[3]:
            out += bytes([0xFF, r, g, b, a])
        else:
            # Differences wrap around at 256, as signed bytes.
            signed = lambda v: (v + 128) % 256 - 128
            dr, dg, db = (signed(c - p) for c, p in zip(px[:3], previous[:3]))
            if all(-2 <= d <= 1 for d in (dr, dg, db)):
                out.append(0x40 | (dr + 2) << 4 | (dg + 2) << 2 | (db + 2))
            elif -32 <= dg <= 31 and -8 <= dr - dg <= 7 and -8 <= db - dg <= 7:
                out += bytes([0x80 | (dg + 32), (dr - dg + 8) << 4 | (db - dg + 8)])
            else:
                out += bytes([0xFE, r, g, b])
        seen[slot] = px
        previous = px
    return bytes(out) + bytes([0, 0, 0, 0, 0, 0, 0, 1])
