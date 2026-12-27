#!/usr/bin/env python3
"""Cuts and shrinks the raw pictures of Blender for the book. Usage: crop.py <raw-folder> <out-folder> [--addon | --city | --playground]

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

# The add-on's pictures (workflow_shots.py), for docs/images/workflow/: a panel is cut
# below its last line by itself (`None` for the bottom), since panels differ in length.
ADDON = {name: (0.065, 0.085, 1.0, None) for name in (
    "panel-guard", "panel-door", "panel-lamp-copy", "panel-lamp-plain", "panel-lamp-root", "panel-crates", "panel-spawner",
    "panel-wrong", "panel-typo", "panel-lod", "panel-search", "panel-role", "panel-game",
    "panel-vector", "panel-mesh", "panel-direction", "panel-color-alpha", "panel-asset")}
ADDON["view-hints"] = (0.1, 0.22, 0.95, 0.76)
# The Outliner with collections inside collections (nesting_shots.py).
ADDON["outliner-nesting"] = (0.0, 0.045, 1.0, None)

# The city's pictures (city_shots.py), for docs/images/distances/.
CITY = {name: (0.065, 0.085, 1.0, None) for name in (
    "city-bin-copy", "city-bin-own", "city-bin-root", "city-car-copy", "city-car-root", "city-block-copy",
    "city-block-root", "city-block-lod", "city-rotunda-root", "city-tower-copy", "city-crowd")}
CITY["city-rings"] = (0.0, 0.06, 1.0, 1.0)
CITY["city-street"] = (0.0, 0.06, 1.0, 1.0)

# The playground's (playground_shots.py), for docs/images/playground/.
PLAYGROUND = {name: (0.065, 0.085, 1.0, None) for name in ("guard", "hero", "ram-area", "drone", "camera", "edge")}
PLAYGROUND["view"] = (0.0, 0.25, 0.94, 0.72)


def last_line(picture):
    """The share of the picture's height where its content ends: below it every row is
    of one colour (the editor's empty background)."""
    width, height = picture.size
    pixels = picture.load()
    # (Not the last rows nor the right edge: the area's rounded corners are there.)
    for y in range(height - 24, 0, -1):
        first = pixels[width // 8, y]
        if any(pixels[x, y] != first for x in range(width // 8, width - 24, 3)):
            return min(1.0, (y + 12) / height)
    return 1.0


raw, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
for name, (left, top, right, bottom) in (PLAYGROUND if "--playground" in sys.argv else CITY if "--city" in sys.argv else ADDON if "--addon" in sys.argv else KEEP).items():
    path = os.path.join(raw, name + ".png")
    if not os.path.exists(path):
        print(f"crop: no {name}.png: Blender did not write it")
        continue
    picture = Image.open(path).convert("RGB")
    width, height = picture.size
    bottom = last_line(picture) if bottom is None else bottom
    picture = picture.crop((int(left * width), int(top * height), int(right * width), int(bottom * height)))
    if width > 700:  # a narrow area is over 700 pixels wide only at twice the size
        picture = picture.resize((picture.width // 2, picture.height // 2), Image.LANCZOS)
    picture = picture.quantize(64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    target = os.path.join(out, name + ".png")
    picture.save(target, optimize=True)
    print(f"crop: {target} {picture.width}x{picture.height}, {os.path.getsize(target) // 1024} KB")
