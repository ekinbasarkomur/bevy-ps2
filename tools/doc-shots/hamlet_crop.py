#!/usr/bin/env python3
"""Cuts and shrinks the raw pictures hamlet_shots.py took, as tools/doc-shots/crop.py does
for its own. Usage: hamlet_crop.py <raw-folder> <docs/images folder>

For each raw picture: the folder and name it gets, the part to keep (left, top, right,
bottom as shares of its width and height) and how much it is shrunk (0.5: halved, as a
picture from a high-density screen is; 0.75 where small writing must stay readable).
Stored with at most 64 colours (128 for the 3D views, which have gradients).
"""
import os
import sys

from PIL import Image

PANEL = (0.0, 0.045, 1.0, 0.70)
VIEW = (0.0, 0.07, 1.0, 0.93)
KEEP = {
    "hamlet-outliner": ("blender", (0.0, 0.035, 1.0, 0.745), 0.5),
    "hamlet-level": ("blender", VIEW, 0.5),
    "hamlet-collision": ("blender", VIEW, 0.5),
    "marker-empty": ("blender", VIEW, 0.5),
    "exporter-level": ("blender", (0.0, 0.045, 1.0, 1.0), 0.5),
    "exporter-level-2": ("blender", (0.0, 0.11, 1.0, 0.70), 0.5),
    "exporter-level-4": ("blender", (0.0, 0.03, 1.0, 0.30), 0.5),
    "menu-file": ("blender", (0.2578, 0.056, 0.3992, 0.6325), 0.5),
    "material-texture": ("blender", (0.02, 0.33, 0.98, 0.70), 0.5),
    "material-cutout": ("blender", (0.03, 0.34, 1.0, 0.70), 0.75),
    "material-vertex-colours": ("blender", (0.03, 0.34, 1.0, 0.70), 0.75),
    "material-pond": ("blender", (0.0, 0.30, 1.0, 0.86), 0.5),
    "material-fence": ("blender", (0.0, 0.30, 1.0, 0.86), 0.5),
    "vertex-colours-panel": ("blender", (0.0, 0.045, 1.0, 0.47), 0.5),
    "vertex-colours-viewport": ("blender", VIEW, 0.5),
    "nla-walker": ("blender", (0.0, 0.0, 0.54, 0.375), 0.5),
    "property-new-1": ("blender-properties", PANEL, 0.5),
    "property-new-2": ("blender-properties", PANEL, 0.5),
    "property-new-3": ("blender-properties", PANEL, 0.5),
    "property-edit": ("blender-properties", (0.0, 0.175, 0.3516, 0.6875), 0.5),
    "properties-rotate": ("blender-properties", PANEL, 0.5),
    "properties-start": ("blender-properties", PANEL, 0.5),
    "properties-pond-edge": ("blender-properties", PANEL, 0.5),
    "properties-lantern-pond": ("blender-properties", PANEL, 0.5),
}
RENAME = {"exporter-level": "exporter-hamlet", "exporter-level-2": "exporter-vertex-colours", "exporter-level-4": "exporter-animation", "menu-file": "export-all-collections"}
MANY_COLOURS = {"hamlet-level", "hamlet-collision", "marker-empty", "vertex-colours-viewport"}

raw, out = sys.argv[1], sys.argv[2]
for name, (folder, (left, top, right, bottom), scale) in KEEP.items():
    path = os.path.join(raw, name + ".png")
    if not os.path.exists(path):
        print(f"crop: no {name}.png: Blender did not write it")
        continue
    picture = Image.open(path).convert("RGB")
    width, height = picture.size
    picture = picture.crop((int(left * width), int(top * height), int(right * width), int(bottom * height)))
    picture = picture.resize((int(picture.width * scale), int(picture.height * scale)), Image.LANCZOS)
    colours = 128 if name in MANY_COLOURS else 64
    picture = picture.quantize(colours, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    os.makedirs(os.path.join(out, folder), exist_ok=True)
    target = os.path.join(out, folder, RENAME.get(name, name) + ".png")
    picture.save(target, optimize=True)
    print(f"crop: {target} {picture.width}x{picture.height}, {os.path.getsize(target) // 1024} KB")
