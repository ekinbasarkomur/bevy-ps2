#!/usr/bin/env python3
"""Draws this example's pictures and writes them as QOI files into assets/.

The art is original and made here in code, so the repository needs no image editor to
reproduce it. Run from anywhere: `python3 examples/pictures/make-assets.py`.
"""
import os, sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, "..", "..", "tools"))
import qoi

CLEAR = (0, 0, 0, 0)


def lantern():
    """A 48x64 paper lantern: a glowing oval body with ribs, a cap, a base and a cord."""
    w, h = 48, 64
    px = [CLEAR] * (w * h)
    for y in range(h):
        for x in range(w):
            dx, dy = (x - 23.5) / 19.0, (y - 34.0) / 22.0
            inside = dx * dx + dy * dy
            if inside <= 1.0:
                glow = 1.0 - inside                      # brightest in the middle
                rib = (y % 7) == 3
                r = int(200 + 55 * glow) - (40 if rib else 0)
                g = int(70 + 150 * glow) - (40 if rib else 0)
                b = int(30 + 60 * glow) - (20 if rib else 0)
                edge = inside > 0.86
                px[y * w + x] = (120, 30, 20, 255) if edge else (r, g, b, 255)
            elif 16 <= x <= 31 and (8 <= y <= 12 or 56 <= y <= 60):
                px[y * w + x] = (60, 40, 30, 255)        # cap and base
            elif 23 <= x <= 24 and y < 8:
                px[y * w + x] = (90, 70, 50, 255)        # cord
    return w, h, px


def hills():
    """A 100x60 landscape (not power-of-two on purpose): sky gradient, a sun, two rows of hills."""
    import math
    w, h = 100, 60
    px = []
    for y in range(h):
        for x in range(w):
            sky = (40 + y * 2, 60 + y * 2, 140 + y)
            sun = (x - 72) ** 2 + (y - 18) ** 2
            far = 34 + 6 * math.sin(x / 9.0)
            near = 46 + 5 * math.sin(x / 6.0 + 2.0)
            if y >= near:
                c = (30, 110 - (y - 46), 60)
            elif y >= far:
                c = (50, 90, 110)
            elif sun <= 81:
                c = (255, 230, 120)
            else:
                c = sky
            px.append(tuple(max(0, min(255, int(v))) for v in c) + (255,))
    return w, h, px


def shade():
    """An 8x8 soft-edged dark square: a half-transparent drop shadow, to test stored alpha."""
    w = h = 8
    px = []
    for y in range(h):
        for x in range(w):
            rim = min(x, y, w - 1 - x, h - 1 - y)
            px.append((0, 0, 0, (60, 110, 150, 170)[rim]))
    return w, h, px


os.makedirs(os.path.join(here, "assets"), exist_ok=True)
for name, (w, h, px) in {"lantern": lantern(), "hills": hills(), "shade": shade()}.items():
    data = qoi.encode(w, h, px)
    open(os.path.join(here, "assets", name + ".qoi"), "wb").write(data)
    print(f"{name}.qoi: {w}x{h}, {len(data)} bytes")
