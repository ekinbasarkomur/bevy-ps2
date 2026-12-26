#!/usr/bin/env python3
"""Puts a picture of every example into its page. Usage: tools/doc-shots/examples.py

The pictures are the thumbnails the gallery takes while it is built (`./x gallery`
first: target/gallery/examples/<name>/thumb.png, the example's own frame buffer after
150 frames or more; see docs/gallery.md). Each is halved, stored with at most 64 colours
as docs/images/examples/<name>.png, and named under "Picture" in the example's page,
docs/examples/<name>.md (the section's text is replaced). An example the gallery has no
picture of (a program for the console only, or one with nothing on screen) keeps what
its page says. The index of the examples (docs/examples/README.md) shows the same
pictures small: `tools/doc-page.py index` brings it in step.
"""
import os
import re

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PAGES = os.path.join(ROOT, "docs", "examples")
OUT = os.path.join(ROOT, "docs", "images", "examples")

os.makedirs(OUT, exist_ok=True)
made, without = 0, []
for file in sorted(os.listdir(PAGES)):
    name = file[:-3]
    if not file.endswith(".md") or file == "README.md":
        continue
    thumb = os.path.join(ROOT, "target", "gallery", "examples", name, "thumb.png")
    target = os.path.join(OUT, name + ".png")
    if os.path.exists(thumb):
        picture = Image.open(thumb).convert("RGB")
        picture = picture.resize((picture.width // 2, picture.height // 2), Image.LANCZOS)
        picture.quantize(64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(target, optimize=True)
        made += 1
    if not os.path.exists(target):
        without.append(name)
        continue
    path = os.path.join(PAGES, file)
    text = open(path, encoding="utf-8").read()
    line = f"![The example {name} on screen](../images/examples/{name}.png)"
    new = re.sub(r"(^## Picture\n\n).*?(?=\n## )", lambda found: found.group(1) + line + "\n", text, count=1, flags=re.M | re.S)
    if new != text:
        open(path, "w", encoding="utf-8").write(new)
print(f"examples: {made} pictures made; without a picture: {', '.join(without) or 'none'}")
print("then: python3 tools/doc-page.py index")
