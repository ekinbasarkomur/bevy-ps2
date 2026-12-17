#!/usr/bin/env python3
"""Makes this example's files: a model (OBJ), a sound (WAV) and a picture (QOI).

Everything is original and generated here, so the repository needs no modelling or audio
program to reproduce it. Run from anywhere: `python3 examples/assets/make-assets.py`.
"""
import math, os, struct, sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, "..", "..", "tools"))
import qoi

out = os.path.join(here, "assets")
os.makedirs(out, exist_ok=True)


def tree_obj():
    """A low-poly tree: a square trunk and a six-sided cone of leaves, with texture coordinates."""
    lines = ["# tree: made by make-assets.py"]
    # Trunk: 4 corners at the bottom (y = 0), 4 at the top (y = 1).
    for y in (0.0, 1.0):
        for x, z in ((-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)):
            lines.append(f"v {x} {y} {z}")
    # Leaves: a ring of 6 corners at y = 1, and the tip at y = 3.
    for i in range(6):
        a = i * math.tau / 6
        lines.append(f"v {math.cos(a):.4f} 1.0 {-math.sin(a):.4f}")
    lines.append("v 0 3.0 0")
    # Texture coordinates: the left half of the picture is bark, the right half leaves.
    lines += ["vt 0.05 0.0", "vt 0.45 0.0", "vt 0.45 1.0", "vt 0.05 1.0", "vt 0.55 0.0", "vt 0.95 0.0", "vt 0.75 1.0"]
    # Trunk sides (counter-clockwise from outside), as four-cornered faces.
    for a, b in ((1, 2), (2, 3), (3, 4), (4, 1)):
        lines.append(f"f {b}/2 {a}/1 {a + 4}/4 {b + 4}/3")
    # Leaf sides: ring corner, next ring corner, tip.
    for i in range(6):
        a, b = 9 + i, 9 + (i + 1) % 6
        lines.append(f"f {a}/5 {b}/6 15/7")
    # Underside of the leaves.
    lines.append("f " + " ".join(f"{9 + i}/5" for i in reversed(range(6))))
    return "\n".join(lines) + "\n"


def bark_and_leaves():
    """A 32x32 picture: brown bark stripes on the left, green leaf speckles on the right."""
    px = []
    for y in range(32):
        for x in range(32):
            if x < 16:
                stripe = (x * 3 + y // 5) % 5 == 0
                px.append((90, 60, 35, 255) if stripe else (130, 90, 55, 255))
            else:
                speck = (x * 7 + y * 13) % 11 < 3
                px.append((50, 150, 70, 255) if speck else (40, 110, 55, 255))
    return 32, 32, px


def chime_wav():
    """A two-note chime that fades out: 22 050 Hz, 16-bit, mono (so the loader converts the rate)."""
    rate, seconds = 22050, 0.8
    samples = []
    for i in range(int(rate * seconds)):
        t = i / rate
        note = 660 if t < 0.25 else 990
        fade = max(0.0, 1.0 - t / seconds) ** 2
        samples.append(int(18000 * fade * math.sin(math.tau * note * t)))
    data = struct.pack(f"<{len(samples)}h", *samples)
    header = b"RIFF" + struct.pack("<I", 36 + len(data)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, rate, rate * 2, 2, 16)
    return header + b"data" + struct.pack("<I", len(data)) + data


open(os.path.join(out, "tree.obj"), "w").write(tree_obj())
w, h, px = bark_and_leaves()
open(os.path.join(out, "tree.qoi"), "wb").write(qoi.encode(w, h, px))
open(os.path.join(out, "chime.wav"), "wb").write(chime_wav())
for name in sorted(os.listdir(out)):
    print(f"{name}: {os.path.getsize(os.path.join(out, name))} bytes")
