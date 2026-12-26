#!/usr/bin/env python3
"""Puts a picture of every example into the book. Usage: tools/doc-shots/examples.py

The pictures are the thumbnails the gallery takes while it is built (`./x gallery`
first: target/gallery/examples/<name>/thumb.png, the example's own frame buffer after
150 frames or more; see docs/gallery.md). Each is halved and stored with at most 64
colours as docs/images/examples/<name>.png.

It only adds and updates: an example the gallery has no thumbnail of keeps the picture
it has, and nothing in the book is taken away. Where an example's section (or page) has
a "Picture" sub-section that does not show the picture yet, the picture is put there;
tools/check-docs.py says so when an example with a picture does not show it.
"""
import importlib.util
import os

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "docs", "images", "examples")
spec = importlib.util.spec_from_file_location("doc_page", os.path.join(ROOT, "tools", "doc-page.py"))
doc_page = importlib.util.module_from_spec(spec)
spec.loader.exec_module(doc_page)

os.makedirs(OUT, exist_ok=True)
made, without, placed = 0, [], 0
for name in doc_page.example_names():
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
    part = doc_page.places("examples").get(name)
    if part is None or f"images/examples/{name}.png" in doc_page.text_of(part):
        continue
    where = next((child for child in doc_page.children(part) if child.title == "Picture"), None)
    if where is None:
        continue
    text = doc_page.read(part.path)
    way = os.path.relpath(target, os.path.dirname(os.path.join(ROOT, part.path))).replace(os.sep, "/")
    text = text[:where.body] + f"\n![The example {name} on screen]({way})\n\n" + text[where.next:]
    open(os.path.join(ROOT, part.path), "w", encoding="utf-8").write(text)
    doc_page._book.clear()
    placed += 1
print(f"examples: {made} pictures made, {placed} put into the book; without a picture: {', '.join(without) or 'none'}")
print("then: python3 tools/doc-page.py index")
