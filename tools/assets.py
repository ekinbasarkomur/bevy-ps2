#!/usr/bin/env python3
"""Prepares a game's asset files for the console: called by ./x before every build.

    tools/assets.py <assets-folder> <out-folder>

What it does with each file in the assets folder:
  - `.glb` / `.gltf` (a scene exported from Blender): converted to a `.scn` scene file plus
    one `.qoi` picture per texture (see tools/gltf2scene.py)
  - `.png`, `.jpg`, `.bmp` (pictures): converted to `.qoi`, reduced to 256 colours so they
    are stored as palette textures. A name ending in `.full.png` keeps all its colours.
  - `.blend`, `.blend1`, `.bin` next to a .gltf, and files starting with "." are left out
  - everything else (`.qoi`, `.wav`, `.obj`, ...) is copied as it is

The out folder is emptied first, so it holds exactly what the game can load.
"""
import os, shutil, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

if len(sys.argv) != 3:
    sys.exit(__doc__)
source, out = sys.argv[1], sys.argv[2]
shutil.rmtree(out, ignore_errors=True)
os.makedirs(out)
if not os.path.isdir(source):
    sys.exit(0)

PICTURES = (".png", ".jpg", ".jpeg", ".bmp")
for name in sorted(os.listdir(source)):
    path = os.path.join(source, name)
    stem, extension = os.path.splitext(name.lower())
    if name.startswith(".") or os.path.isdir(path) or extension in (".blend", ".blend1", ".py"):
        continue
    if extension in (".glb", ".gltf"):
        import gltf2scene

        gltf2scene.convert(path, out)
    elif extension in PICTURES:
        import qoi
        from PIL import Image

        picture = Image.open(path).convert("RGBA")
        keep_all = stem.endswith(".full")
        if keep_all:
            stem = stem[: -len(".full")]
        elif len(set(picture.getdata())) > 255:
            # 255, not 256: a picture whose sides are not powers of two is padded with
            # transparent pixels when loaded, and that is one more colour.
            picture = picture.quantize(255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGBA")
        data = qoi.encode(picture.width, picture.height, list(picture.getdata()))
        open(os.path.join(out, stem + ".qoi"), "wb").write(data)
        print(f"assets: {name} -> {stem}.qoi ({picture.width}x{picture.height}, {'all colours' if keep_all else 'palette'})")
    elif extension == ".bin" and any(n.lower().endswith(".gltf") for n in os.listdir(source)):
        continue
    else:
        shutil.copy(path, os.path.join(out, name))
