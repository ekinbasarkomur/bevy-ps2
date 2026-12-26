#!/usr/bin/env python3
"""Cuts and shrinks the raw pictures of Blender for the book. Usage: crop.py <raw-folder> <out-folder>

Each picture is cut to the part that matters, halved (the window is drawn at twice the
size on a high-density screen; a picture from an ordinary screen is kept as it is) and
stored with at most 64 colours, which keeps a picture of a user interface sharp and small.
"""
import os
import sys

from PIL import Image

# The part to keep of each raw picture, as shares of its width and height:
# (left, top, right, bottom). The top strip left out is the editor's own header.
PANEL = (0.0, 0.045, 1.0, 0.72)
KEEP = {
    "collections": (0.0, 0.045, 1.0, 0.74),
    "properties-trigger": PANEL,
    "properties-spawn-point": PANEL,
    "properties-lod": PANEL,
    "properties-ledge": PANEL,
    "properties-no-grab": PANEL,
    "properties-event": PANEL,
    "exporter": (0.0, 0.045, 1.0, 1.0),
    "nla-tracks": (0.0, 0.0, 0.56, 0.42),
    "scene": (0.0, 0.07, 1.0, 0.93),
}

raw, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
for name, (left, top, right, bottom) in KEEP.items():
    path = os.path.join(raw, name + ".png")
    if not os.path.exists(path):
        print(f"crop: no {name}.png: Blender did not write it")
        continue
    picture = Image.open(path).convert("RGB")
    width, height = picture.size
    picture = picture.crop((int(left * width), int(top * height), int(right * width), int(bottom * height)))
    if width > 700:  # a narrow area is over 700 pixels wide only at twice the size
        picture = picture.resize((picture.width // 2, picture.height // 2), Image.LANCZOS)
    picture = picture.quantize(64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    target = os.path.join(out, name + ".png")
    picture.save(target, optimize=True)
    print(f"crop: {target} {picture.width}x{picture.height}, {os.path.getsize(target) // 1024} KB")
