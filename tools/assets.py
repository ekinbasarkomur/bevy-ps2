#!/usr/bin/env python3
"""Prepares a game's asset files for the console: called by ./x before every build.

    tools/assets.py <assets-folder> <out-folder> [--unknown-kind=warn]

What it does with each file in the assets folder and the folders inside it (a game's
Blender exports go by kind into assets/levels/, collision/, props/ and characters/):
  - `.glb` / `.gltf` (a scene exported from Blender): converted to a `.scn` scene file plus
    one `.qoi` picture per texture (see tools/gltf2scene.py)
  - `.png`, `.jpg`, `.bmp` (pictures): converted to `.qoi`, reduced to 255 colours so they
    are stored as palette textures. A name ending in `.full.png` keeps all its colours.
  - `.mp3`, `.ogg`, `.flac`, `.m4a` (music): converted with ffmpeg to a `.wav` with 16-bit
    mono samples at 24,000 a second, the format `Audio::play_music` plays from a file
  - `lod.toml` at the top of the folder: the game's settings for the automatic levels of
    detail, read by the converter and not copied (tools/lod.py, docs/lod.md)
  - `properties.json` at the top of the folder: the game's list of properties and kinds
    (tools/props.py, docs/workflow/), which the converter checks every object against
    and which is not copied. A `Kind` the game does not have stops the build, or with
    `--unknown-kind=warn` is only a warning
  - `.blend`, `.blend1`, `.bin` next to a .gltf, and files starting with "." are left out
  - everything else (`.qoi`, `.wav`, `.obj`, ...) is copied as it is

The out folder is emptied first, so it holds exactly what the game can load.
"""
import os, shutil, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

flags = dict(a[2:].split("=", 1) for a in sys.argv[1:] if a.startswith("--") and "=" in a)
arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
if len(arguments) != 2:
    sys.exit(__doc__)
source, out = arguments
shutil.rmtree(out, ignore_errors=True)
os.makedirs(out)
if not os.path.isdir(source):
    sys.exit(0)

PICTURES = (".png", ".jpg", ".jpeg", ".bmp")
# The game's level-of-detail settings, if it has any, and where simplified meshes are
# remembered between builds (beside the converted files, which are made anew each time).
lod_options = {
    "lod-settings": os.path.join(source, "lod.toml"),
    "lod-cache": os.path.join(os.path.dirname(os.path.abspath(out)), ".lod-cache"),
    # The game's list of properties and kinds, which every object's custom properties
    # are checked against when the file is there (tools/props.py), and what a `Kind`
    # that the game does not have does: "fail" (the default) or "warn".
    "properties": os.path.join(source, "properties.json"),
    "unknown-kind": flags.get("unknown-kind") or "fail",
}
# Where each kind of Blender collection is exported to, by the prefix of its name.
FOLDERS = {"LVL_": "levels", "COL_": "collision", "PROP_": "props", "CH_": "characters"}


def files_in(folder):
    """Every file under `folder`, as paths relative to it with "/" between parts."""
    for root, folders, names in os.walk(folder):
        folders[:] = sorted(f for f in folders if not f.startswith("."))
        for name in sorted(names):
            yield os.path.relpath(os.path.join(root, name), folder).replace(os.sep, "/")


for relative in files_in(source):
    path = os.path.join(source, relative)
    name = os.path.basename(relative)
    folder = os.path.dirname(relative)
    stem, extension = os.path.splitext(name)
    extension = extension.lower()
    if name.startswith(".") or extension in (".blend", ".blend1", ".py"):
        continue
    # The level-of-detail settings are for the converter, not the game (docs/lod.md).
    if relative == "lod.toml":
        continue
    # The list of properties and kinds is for the converter and the Blender add-on.
    if relative == "properties.json":
        continue
    target_folder = os.path.join(out, folder)
    os.makedirs(target_folder, exist_ok=True)
    prefix = folder + "/" if folder else ""
    if extension in (".glb", ".gltf"):
        import gltf2scene

        # A collection's prefix says which folder it belongs in; say so if it is elsewhere.
        for mark, home in FOLDERS.items():
            if stem.startswith(mark) and folder != home:
                print(f"assets: note: {relative} is a {mark} collection; it belongs in {home}/")
        gltf2scene.convert(path, target_folder, prefix=prefix, options=lod_options)
    elif extension in PICTURES:
        import qoi
        from PIL import Image

        picture = Image.open(path).convert("RGBA")
        keep_all = stem.lower().endswith(".full")
        if keep_all:
            stem = stem[: -len(".full")]
        elif len(set(picture.getdata())) > 255:
            # 255, not 256: a picture whose sides are not powers of two is padded with
            # transparent pixels when loaded, and that is one more colour.
            picture = picture.quantize(255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGBA")
        data = qoi.encode(picture.width, picture.height, list(picture.getdata()))
        open(os.path.join(target_folder, stem + ".qoi"), "wb").write(data)
        print(f"assets: {relative} -> {prefix}{stem}.qoi ({picture.width}x{picture.height}, {'all colours' if keep_all else 'palette'})")
    elif extension in (".mp3", ".ogg", ".flac", ".m4a"):
        # Music: to the one format the engine plays from a file, with ffmpeg.
        import subprocess

        target = os.path.join(target_folder, stem + ".wav")
        done = subprocess.run(
            ["ffmpeg", "-loglevel", "error", "-y", "-i", path, "-ac", "1", "-ar", "24000", "-c:a", "pcm_s16le", target]
        )
        if done.returncode != 0:
            sys.exit(f"assets: could not convert {relative} (is ffmpeg installed?)")
        print(f"assets: {relative} -> {prefix}{stem}.wav ({os.path.getsize(target) // 1024} KB, 48 KB per second of music)")
    elif extension == ".bin" and any(n.lower().endswith(".gltf") for n in os.listdir(os.path.dirname(path))):
        continue
    else:
        shutil.copy(path, os.path.join(target_folder, name))
