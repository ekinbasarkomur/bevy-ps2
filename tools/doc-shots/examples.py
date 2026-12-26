#!/usr/bin/env python3
"""Puts a picture of every example into docs/examples.md. Usage: tools/doc-shots/examples.py

The pictures are the thumbnails the gallery takes while it is built (`./x gallery`
first: target/gallery/examples/<name>/thumb.png, the example's own frame buffer after
150 frames or more; see docs/gallery.md). Each is halved, stored with at most 64 colours
as docs/images/examples/<name>.png, and named in docs/examples.md under the example's
heading (the line is replaced if it is there already). An example the gallery has no
picture of (a program for the console only, or one with nothing on screen) gets none.
"""
import os
import re

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PAGE = os.path.join(ROOT, "docs", "examples.md")
OUT = os.path.join(ROOT, "docs", "images", "examples")

os.makedirs(OUT, exist_ok=True)
lines, out, made, without = open(PAGE, encoding="utf-8").read().split("\n"), [], 0, []
at = 0
while at < len(lines):
    line = lines[at]
    out.append(line)
    at += 1
    heading = re.fullmatch(r"### `([\w-]+)`", line)
    if not heading:
        continue
    name = heading.group(1)
    # The picture line of an earlier run, with the empty line before it.
    if at + 1 < len(lines) and lines[at] == "" and lines[at + 1].startswith("![The example "):
        at += 2
    thumb = os.path.join(ROOT, "target", "gallery", "examples", name, "thumb.png")
    target = os.path.join(OUT, name + ".png")
    if os.path.exists(thumb):
        picture = Image.open(thumb).convert("RGB")
        picture = picture.resize((picture.width // 2, picture.height // 2), Image.LANCZOS)
        picture.quantize(64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(target, optimize=True)
        made += 1
    if os.path.exists(target):
        out.extend(["", f"![The example {name} on screen](images/examples/{name}.png)"])
    else:
        without.append(name)
open(PAGE, "w", encoding="utf-8").write("\n".join(out))
print(f"examples: {made} pictures made; without a picture: {', '.join(without) or 'none'}")
