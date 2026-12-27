#!/usr/bin/env python3
"""Cuts the frames of the city's photo tour for docs/distances.md, and puts those that
belong together side by side. Usage: city_frames.py <folder-of-ppm-frames> <out-folder>

Run by tools/doc-shots/city-frames.sh, which says where the frames come from.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

raw, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
FONT = ImageFont.load_default(size=15)


# What the game printed for each picture: its frame, triangles and meshes drawn.
DRAWN = {}
for line in open(os.path.join(raw, "shots.txt")):
    _, name, _, triangles, meshes = line.split()
    DRAWN[name] = f"{int(triangles):,} triangles in {meshes} meshes"


def frame(name):
    return Image.open(os.path.join(raw, name + ".ppm")).convert("RGB")


def save(picture, name):
    target = os.path.join(out, name + ".png")
    picture.quantize(160, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).save(target, optimize=True)
    print(f"city-frames: {target} {picture.width}x{picture.height}, {os.path.getsize(target) // 1024} KB")


def beside(parts, name, width=400):
    """Pictures side by side, each `width` pixels wide with a line of text under it."""
    scaled = [(picture.resize((width, picture.height * width // picture.width), Image.LANCZOS), text) for picture, text in parts]
    height = max(picture.height for picture, _ in scaled)
    sheet = Image.new("RGB", (len(scaled) * (width + 8) - 8, height + 26), (255, 255, 255))
    pen = ImageDraw.Draw(sheet)
    for n, (picture, text) in enumerate(scaled):
        sheet.paste(picture, (n * (width + 8), 0))
        pen.text((n * (width + 8) + 4, height + 4), text, fill=(0, 0, 0), font=FONT)
    save(sheet, name)


# The round hall from 20, 40 and 75 m: the whole frames, then the hall alone, cut so
# that it is the same size in all three (it is in the middle of each frame, and as
# many times smaller as the camera is farther).
LEVELS = [("lod-near", 20.0, "20 m: 600 triangles"), ("lod-middle", 40.0, "40 m: 149 triangles (from 27 m)"), ("lod-far", 75.0, "75 m: 36 triangles (from 53 m)")]
beside([(frame(name), text) for name, _, text in LEVELS], "city-lod-distances")
same = []
for name, metres, text in LEVELS:
    picture = frame(name)
    half = int(picture.height * 0.46 * 20.0 / metres)
    middle = (picture.width // 2, picture.height // 2)
    cut = picture.crop((middle[0] - half, middle[1] - half, middle[0] + half, middle[1] + half))
    same.append((cut.resize((300, 300), Image.LANCZOS if half > 150 else Image.NEAREST), text.split(": ")[1].split(" (")[0]))
beside(same, "city-lod-levels", 300)

beside([(frame("street-no-distance"), "No draw distance: " + DRAWN["street-no-distance"]), (frame("street-no-fog"), "80 m: " + DRAWN["street-no-fog"])], "city-distance-off-on")
beside([(frame("street-no-fog"), "80 m, no fog"), (frame("street"), "80 m, fog from 40 m to 72 m")], "city-fog-off-on")
beside([(frame("street-40"), "40 m, fog to 36 m"), (frame("street"), "80 m, fog to 72 m"), (frame("street-120"), "120 m, fog to 108 m")], "city-distances")
beside([(frame(f"above-{size}"), f"{size} m: " + DRAWN[f"above-{size}"]) for size in (64, 32, 16)], "city-pieces")
beside([(frame("above-no-distance"), "No distance: " + DRAWN["above-no-distance"]), (frame("above-32"), "80 m: " + DRAWN["above-32"]), (frame("above-fog"), "80 m with its fog")], "city-above")
# The game beside the same place in Blender (city-street.png, which
# tools/doc-shots/run.sh takes).
blender = os.path.join(out, "city-street.png")
if os.path.exists(blender):
    beside([(Image.open(blender).convert("RGB").crop((0, 60, 606, 545)), "In Blender"), (frame("street"), "In the game")], "city-blender-game")
picture = frame("street")
# The example's picture in docs/examples.md.
out = os.path.join(out, "..", "examples")
save(picture.resize((picture.width // 2, picture.height // 2), Image.LANCZOS), "city")
