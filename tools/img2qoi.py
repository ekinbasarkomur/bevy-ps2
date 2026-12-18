#!/usr/bin/env python3
"""Converts an image (PNG, BMP, JPEG, ... anything Pillow reads) to QOI for a PS2 game.

    tools/img2qoi.py picture.png [picture.qoi]

Needs Pillow (`pip install pillow`). Keep images small: a PS2 texture is at most 256x256,
and about 1.5 MB of video memory is available for all textures together.
"""
import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qoi

if len(sys.argv) not in (2, 3):
    sys.exit(__doc__)
try:
    from PIL import Image
except ImportError:
    sys.exit("img2qoi: Pillow is not installed (pip install -r requirements.txt)")

source = sys.argv[1]
target = sys.argv[2] if len(sys.argv) == 3 else os.path.splitext(source)[0] + ".qoi"
image = Image.open(source).convert("RGBA")
if max(image.size) > 256:
    print(f"img2qoi: warning: {image.size[0]}x{image.size[1]} is larger than a PS2 texture (256x256)")
data = qoi.encode(image.width, image.height, list(image.getdata()))
open(target, "wb").write(data)
print(f"img2qoi: {target}: {image.width}x{image.height}, {len(data)} bytes")
