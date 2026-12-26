#!/usr/bin/env python3
"""Says what a build holds and how it sits against a PS2's budgets: called by ./x after
every build.

    tools/build-report.py <converted-assets-folder> [--full] [--name=<game>]
                          [--elf=<program.elf>] [--wasm=<program.wasm>]

It reads the asset files as ./x prepared them (target/assets/<game>/, see tools/assets.py),
not their sources, so the numbers are those of what the game loads:
  - meshes: triangles in each mesh of each scene file (`.scn`) and `.obj`, and in total
  - collision (`collision/COL_*.scn`): the lookup cell the converter chose for each, and
    how full the cells are with it and with the usual 4 m; how many grab points (ledges)
    it holds (tools/gltf2scene.py)
  - textures (`.qoi`): size, how the engine stores it (8-bit palette if it has at most 256
    colours, else 32-bit) and the video memory it takes, counted in the GS's blocks of
    256 bytes exactly as crates/ps2-gs/src/texture.rs counts them
  - sound (`.wav`) bytes, all asset bytes, and the program's size

Video memory is 4 MB. The two screen buffers come first, a 3D game's depth buffer takes
its share from the top (crates/ps2-gs/src/display.rs) and the built-in font is a small
texture; what is left is for the game's textures. The budget printed is a PAL console's
(640x512, the larger picture and so the smaller budget); an NTSC console has more.

Without --full it prints one line (nothing for a game without asset files), and warnings
if a budget is exceeded or close. The
warnings assume everything is loaded at once, which a game with several levels need not do.
Nothing here fails the build: tools/elf-size.py does that for the program's size.
"""
import importlib.util, os, re, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import qoi

# --- The GS's video memory, as crates/ps2-gs counts it -------------------------------
VRAM_BLOCKS = 16384          # 4 MB in blocks of 256 bytes
PAGE_BLOCKS = 32
PALETTE_BLOCKS = 4           # a palette is 16x16 pixels of 32 bits
FONT_BLOCKS = 64             # the built-in font: a 64x64 texture of 32 bits
LARGEST = 512                # sides of the largest texture the engine loads
WIDTH = 640
HEAP = 26 * 1024 * 1024      # of a PS2's 32 MiB (crates/ps2-rt/src/heap.rs)
RAM = 32 * 1024 * 1024
PROGRAM = 4 * 1024 * 1024
CLOSE = 0.8                  # "close to a budget": over this share of it


def blocks_for(width, height, page):
    """Blocks an image takes; `page` is a page's size in its format (texture.rs)."""
    if width <= page[0] and height <= page[1]:
        column, row = (width - 1) * 8 // page[0], (height - 1) * 4 // page[1]
        spread = lambda v: v & 1 | (v & 2) << 1 | (v & 4) << 2
        return (spread(column) | spread(row) << 1) + 1
    return -(-width // page[0]) * -(-height // page[1]) * PAGE_BLOCKS


def free_blocks(height, depth):
    """Blocks left for a game's textures on a screen `height` lines tall (display.rs)."""
    buffers = 2 * (WIDTH * height // 2048) * PAGE_BLOCKS
    depth_buffer = -(-WIDTH * height * 2 // 8192) * PAGE_BLOCKS if depth else 0
    return VRAM_BLOCKS - buffers - depth_buffer - FONT_BLOCKS


def power_of_two(n):
    return 1 << max(0, n - 1).bit_length()


# --- Reading the converted files --------------------------------------------------------
def texture(path):
    """(width, height, format, blocks, warning) of a .qoi as the engine would load it."""
    width, height, found = qoi.colours(open(path, "rb").read())
    # Padded to powers of two with transparent pixels (ps2-image), which are one more colour.
    wide, tall = max(4, power_of_two(width)), power_of_two(height)
    stored = {(r, g, b, (a + 1) // 2) for r, g, b, a in found}
    if (wide, tall) != (width, height):
        stored.add((0, 0, 0, 0))
    size = f"{width}x{height}" + (f" (in {wide}x{tall})" if (wide, tall) != (width, height) else "")
    if len(stored) <= 256:
        kind, blocks = "palette", blocks_for(wide, tall, (128, 64)) + PALETTE_BLOCKS
    else:
        kind, blocks = "32-bit", blocks_for(wide, tall, (64, 32))
    return size, kind, blocks, wide > LARGEST or tall > LARGEST


def text_at(data, at):
    return data[at + 1 : at + 1 + data[at]].decode("utf-8", "replace"), at + 1 + data[at]


def scene_meshes(path):
    """[(name, triangles)] for the meshes of a .scn file (format: crates/bevy_ps2/src/scene.rs).
    A mesh is named after the first object that shows it."""
    data = open(path, "rb").read()
    magic, _version, textures, materials, meshes, objects = struct.unpack_from("<4s5H", data, 0)
    if magic != b"P2SC":
        raise ValueError("not a scene file")
    at = 18
    for _ in range(textures):
        _, at = text_at(data, at)
        at += 1
    at += materials * 8
    triangles = []
    for _ in range(meshes):
        _material, corners, count, has = struct.unpack_from("<HHHB", data, at)
        per_corner = 12 + (12 if has & 1 else 0) + (8 if has & 2 else 0) + (4 if has & 4 else 0) + (4 if has & 8 else 0)
        at += 12 + corners * per_corner + count * 6
        triangles.append(count)
    names = [""] * meshes
    for _ in range(objects):
        name, at = text_at(data, at)
        _parent, first, count = struct.unpack_from("<hHH", data, at)
        at += 8 + 14 * 4
        for mesh in range(first, min(first + count, meshes)):
            # An object with several materials has a mesh for each.
            names[mesh] = names[mesh] or (name if count == 1 else f"{name} #{mesh - first + 1}")
        properties = data[at]
        at += 1
        for _ in range(properties):
            _, at = text_at(data, at)
            kind = data[at]
            at += 1
            if kind == 0:
                at += 4
            else:
                _, at = text_at(data, at)
    return list(zip(names, triangles))


def scene_lods(path):
    """The levels of detail in a .scn file: objects `X` with objects `X_LOD1`, `X_LOD2`
    ... beside them (made by hand or by the converter, tools/lod.py). For each: [(version
    name, triangles, mesh bytes, texture sizes, distance)], finest first."""
    data = open(path, "rb").read()
    _magic, _version, textures, materials, meshes, objects = struct.unpack_from("<4s5H", data, 0)
    at, names = 18, []
    for _ in range(textures):
        name, at = text_at(data, at)
        names.append(name)
        at += 1
    material_texture = [struct.unpack_from("<h", data, at + 8 * m + 4)[0] for m in range(materials)]
    at += materials * 8
    parts = []
    for _ in range(meshes):
        material, corners, count, has = struct.unpack_from("<HHHB", data, at)
        per_corner = 12 + (12 if has & 1 else 0) + (8 if has & 2 else 0) + (4 if has & 4 else 0) + (4 if has & 8 else 0)
        size = 12 + corners * per_corner + count * 6
        parts.append((material, count, size))
        at += size
    found = {}
    for _ in range(objects):
        name, at = text_at(data, at)
        _parent, first, count = struct.unpack_from("<hHH", data, at)
        at += 8 + 14 * 4
        properties = {}
        number = data[at]
        at += 1
        for _ in range(number):
            key, at = text_at(data, at)
            kind = data[at]
            at += 1
            if kind == 0:
                properties[key] = struct.unpack_from("<f", data, at)[0]
                at += 4
            else:
                properties[key], at = text_at(data, at)
        found[name] = (parts[first : first + count], properties)
    folder = os.path.dirname(path)
    root = folder
    for _ in range(names[0].count("/") if names else 0):
        root = os.path.dirname(root)

    def picture_size(texture):
        if texture < 0 or texture >= len(names):
            return None
        file = os.path.join(root, names[texture])
        if not os.path.isfile(file):
            return None
        width, height, _ = qoi.colours(open(file, "rb").read())
        return f"{width}x{height}"

    out = {}
    for name in sorted(found):
        level = 1
        while f"{name}_LOD{level}" in found:
            level += 1
        if level == 1:
            continue
        versions = []
        for k in range(level):
            label = name if k == 0 else f"{name}_LOD{k}"
            meshes_of, properties = found[label]
            sizes = sorted({s for s in (picture_size(material_texture[m]) for m, _, _ in meshes_of if m < len(material_texture)) if s})
            distance = 0.0 if k == 0 else properties.get("LodDistance", 20.0 * k)
            versions.append((label, sum(c for _, c, _ in meshes_of), sum(b for _, _, b in meshes_of), sizes, distance))
        out[name] = versions
    return out


def collision_cell(path):
    """The lookup-cell figures at the end of a converted COL_ file (tools/gltf2scene.py,
    collision_grid), or None: (cell, middle triangle size, (across, deep, most, mean) with
    that cell, the same with 4 m, grab points (pieces, bytes) or None). The grab points,
    if any, come after the cell and end the file: the data, u32 its length, "LDGE"."""
    data = open(path, "rb").read()
    ledges = None
    if data[-4:] == b"LDGE" and len(data) >= 8:
        length = struct.unpack_from("<I", data, len(data) - 8)[0]
        start = len(data) - 8 - length
        if start < 0 or length < 18:
            return None
        ledges = (struct.unpack_from("<H", data, start + 16)[0], length + 8)
        data = data[:start]
    if len(data) < 32 or data[-32:-28] != b"CELL":
        return None
    cell, median, a0, d0, m0, mean0, a1, d1, m1, mean1 = struct.unpack_from("<2f3Hf3Hf", data, len(data) - 28)
    return cell, median, (a0, d0, m0, mean0), (a1, d1, m1, mean1), ledges


def obj_triangles(path):
    """Triangles of an .obj file: a face of n corners is n - 2 of them."""
    total = 0
    for line in open(path, encoding="utf-8", errors="replace"):
        if line.startswith("f "):
            total += max(0, len(line.split()) - 3)
    return total


LOD = re.compile(r"^(.*)_LOD(\d+)$")


def versions(meshes):
    """Lines with the triangles of each version, for props in version files
    (`PROP_Tower`, `PROP_Tower_LOD1` ...) and for objects in versions inside one scene
    (`Rock`, `Rock_LOD1` ...): docs/tiles.md and docs/models.md."""
    groups = {}
    for file, mesh, count in meshes:
        stem = os.path.splitext(os.path.basename(file))[0]
        if stem.startswith("PROP_"):
            found = LOD.match(stem)
            base, level = (found.group(1), int(found.group(2))) if found else (stem, 0)
            key = (os.path.dirname(file), base, "")
        else:
            # (A mesh with several materials is written as several: "Rock", "Rock.1".)
            found = LOD.match(mesh.split(".")[0])
            base, level = (found.group(1), int(found.group(2))) if found else (mesh.split(".")[0], 0)
            key = (file, base, "in ")
        groups.setdefault(key, {}).setdefault(level, 0)
        groups[key][level] += count
    lines = []
    for (where, base, inside), levels in sorted(groups.items()):
        if len(levels) < 2:
            continue
        counts = ", ".join(f"{levels[n]:,}" for n in sorted(levels))
        name = f"{base} {inside}{where}" if inside else f"{where}/{base}".lstrip("/")
        lines.append(f"  versions {name}: {len(levels)}, triangles finest to coarsest {counts}")
    return lines


def levels_by_size(folder, textures):
    """With several levels (a world in tiles), the largest: what a tile slot must hold
    (Tiles::tile_budget, docs/tiles.md)."""
    sizes = {}
    for root, _, names in os.walk(folder):
        for name in names:
            stem = name.split(".")[0]
            if stem.startswith("LVL_") or stem.startswith("COL_"):
                level = stem[4:]
                entry = sizes.setdefault(level, [0, 0])
                entry[0] += os.path.getsize(os.path.join(root, name))
    for relative, _, _, blocks, _ in textures:
        stem = os.path.basename(relative).split(".")[0]
        if stem.startswith("LVL_") and stem[4:] in sizes:
            sizes[stem[4:]][1] += blocks
    if len(sizes) < 3:
        return []
    largest = sorted(sizes.items(), key=lambda item: -item[1][0])[:3]
    return [f"  levels: {len(sizes)}; the largest " + ", ".join(
        f"{name} {size(files)} with {kb(blocks)} of textures" for name, (files, blocks) in largest)]


def kb(blocks):
    return f"{-(-blocks // 4):,} KB"


def size(n):
    return f"{n / 1048576:.1f} MB" if n >= 1048576 else f"{-(-n // 1024):,} KB"


def main():
    options = dict(a[2:].split("=", 1) if "=" in a else (a[2:], "") for a in sys.argv[1:] if a.startswith("--"))
    folders = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(folders) != 1 or set(options) - {"full", "name", "elf", "wasm"}:
        sys.exit(__doc__)
    folder, full = folders[0], "full" in options

    meshes, textures, notes, warnings, cells, lods = [], [], [], [], [], []
    sound = sounds = total = files = 0
    for root, inside, names in os.walk(folder) if os.path.isdir(folder) else []:
        inside.sort()
        for name in sorted(names):
            path = os.path.join(root, name)
            relative = os.path.relpath(path, folder).replace(os.sep, "/")
            extension = os.path.splitext(name)[1].lower()
            total += os.path.getsize(path)
            files += 1
            try:
                if extension == ".scn":
                    meshes += [(relative, mesh, count) for mesh, count in scene_meshes(path)]
                    lods += [(relative, name, versions) for name, versions in scene_lods(path).items()]
                    if name.startswith("COL_") and collision_cell(path):
                        cells.append((relative, collision_cell(path)))
                elif extension == ".obj":
                    meshes.append((relative, "", obj_triangles(path)))
                elif extension == ".qoi":
                    textures.append((relative, *texture(path)))
                elif extension == ".wav":
                    sound += os.path.getsize(path)
                    sounds += 1
            except (ValueError, IndexError, struct.error):
                notes.append(f"{relative} could not be read: it is cut short or not what its name says")

    triangles = sum(count for _, _, count in meshes)
    video = sum(blocks for _, _, _, blocks, _ in textures)
    # A game with meshes draws in 3D and has a depth buffer; one without is taken as 2D.
    depth = bool(meshes)
    free = free_blocks(512, depth)
    budget = f"{kb(free)} free for textures in {'3D' if depth else '2D'}"

    for name, dimensions, _, _, too_large in textures:
        if too_large:
            warnings.append(f"{name} is {dimensions}: larger than {LARGEST}x{LARGEST}, the most a texture can be; loading it panics")
    if video > free:
        warnings.append(f"the textures take {kb(video)} of video memory and a console has {budget}: they cannot all be loaded at once")
    elif video > free * CLOSE:
        warnings.append(f"the textures take {kb(video)} of video memory, close to the {budget} on a console")
    if total > HEAP:
        warnings.append(f"the assets are {size(total)}: more than the {size(HEAP)} heap of a PS2's {size(RAM)}, so they cannot all be in memory at once")
    elif total > HEAP * CLOSE:
        warnings.append(f"the assets are {size(total)}, close to the {size(HEAP)} heap of a PS2's {size(RAM)}")
    for file, name, versions in lods:
        for (finer, before, _, _, nearer), (label, count, _, _, distance) in zip(versions, versions[1:]):
            if count >= before:
                warnings.append(f"{file}: {label} has {count:,} triangles, no fewer than {finer} ({before:,}): it saves nothing")
            if distance <= nearer:
                warnings.append(f"{file}: {label} is shown from {distance:g} m, no farther than {finer} ({nearer:g} m)")
    program = None
    if options.get("elf") and os.path.isfile(options["elf"]):
        spec = importlib.util.spec_from_file_location("elf_size", os.path.join(HERE, "elf-size.py"))
        elf_size = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(elf_size)
        used = elf_size.program_size(options["elf"])
        program = f"{used / 1024:,.0f} KiB of RAM (budget {PROGRAM // 1024:,} KiB)"
        if PROGRAM * 0.9 < used <= PROGRAM:
            warnings.append(f"the program takes {used / 1024:,.0f} KiB, close to its budget of {PROGRAM // 1024:,} KiB")
    elif options.get("wasm") and os.path.isfile(options["wasm"]):
        program = f"{size(os.path.getsize(options['wasm']))} as a .wasm file (the console's program differs)"

    title = "report" + (f" for {options['name']}" if options.get("name") else "")
    if not full:
        parts = []
        if meshes:
            parts.append(f"{len(meshes)} mesh{'es' if len(meshes) > 1 else ''}, {triangles:,} triangles")
        if textures:
            parts.append(f"{len(textures)} texture{'s' if len(textures) > 1 else ''}, {kb(video)} of video memory ({budget})")
        if sounds:
            parts.append(f"sound {size(sound)}")
        if files:
            parts.append(f"assets {size(total)} in {files} file{'s' if files > 1 else ''}")
            print(f"{title}: " + "; ".join(parts) + "  (--report lists them)")
        elif notes or warnings:
            print(f"{title}:")
    else:
        print(f"{title}:")
        if meshes:
            # The largest first; a screenful, not a catalogue.
            ranked = sorted(meshes, key=lambda m: -m[2])
            shown, rest = ranked[:10], ranked[10:]
            wide = max(len(f"{file}  {mesh}".rstrip()) for file, mesh, _ in shown + [("and 000 smaller meshes", "", 0)])
            print(f"  {'meshes':<{wide + 2}}  triangles")
            for file, mesh, count in shown:
                print(f"    {f'{file}  {mesh}'.rstrip():<{wide}}  {count:>9,}")
            if rest:
                print(f"    {f'and {len(rest)} smaller':<{wide}}  {sum(m[2] for m in rest):>9,}")
            print(f"    {'total, ' + str(len(meshes)) + (' meshes' if len(meshes) > 1 else ' mesh'):<{wide}}  {triangles:>9,}")
        if textures:
            ranked = sorted(textures, key=lambda t: -t[3])
            shown, rest = ranked[:12], ranked[12:]
            wide = max(len(t[0]) for t in shown + [("total, 000 textures",), ("and 000 smaller textures",)])
            sizes = max(len(t[1]) for t in shown)
            print(f"  {'textures':<{wide + 2}}  {'size':<{sizes}}  format   video memory")
            for name, dimensions, kind, blocks, _ in shown:
                print(f"    {name:<{wide}}  {dimensions:<{sizes}}  {kind:<7}  {kb(blocks):>9}")
            if rest:
                print(f"    {f'and {len(rest)} smaller':<{wide}}  {'':<{sizes}}  {'':<7}  {kb(sum(t[3] for t in rest)):>9}")
            print(f"    {'total, ' + str(len(textures)) + (' textures' if len(textures) > 1 else ' texture'):<{wide}}  {'':<{sizes}}  {'':<7}  {kb(video):>9}")
        if lods:
            print("  levels of detail (the triangles, bytes and textures of each version, and from how far it is shown):")
            for file, name, versions in lods:
                print(f"    {file}  {name}")
                for label, count, length, sizes, distance in versions:
                    where = "up close" if distance == 0 else f"from {distance:g} m"
                    print(f"      {label:<28} {count:>7,} triangles  {length:>9,} bytes  texture {', '.join(sizes) or '-':<9}  {where}")
        for name, (cell, median, chosen, usual, ledges) in cells:
            print(
                f"  collision {name}: lookup cell {cell:g} m if the game asks for it (Scenes::use_converter_cells), "
                f"for triangles {median:.2f} m across (the middle size): {chosen[0]}x{chosen[1]} cells, at most {chosen[2]} "
                f"triangles in one, {chosen[3]:.1f} in each that has any; with the usual 4 m: {usual[0]}x{usual[1]} cells, "
                f"at most {usual[2]}, {usual[3]:.1f}"
            )
            print(
                f"  collision {name}: "
                + (f"{ledges[0]} grab points (ledge pieces), {ledges[1]:,} bytes (Ledges::load)" if ledges else "no grab points")
            )
        print(
            f"  video memory: 4,096 KB; on a PAL console {kb(free_blocks(512, False))} are free for textures in 2D "
            f"and {kb(free_blocks(512, True))} in 3D (NTSC: {kb(free_blocks(448, False))} and {kb(free_blocks(448, True))})"
        )
        for line in versions(meshes):
            print(line)
        for line in levels_by_size(folder, textures):
            print(line)
        if sounds:
            print(f"  sound: {size(sound)} in {sounds} file{'s' if sounds > 1 else ''}")
        print(f"  assets: {size(total)} in {files} files (a PS2 has {size(RAM)}, {size(HEAP)} of it for the game's heap)" if files else "  assets: none")
        if program:
            print(f"  program: {program}")
    for note in notes:
        print(f"  note: {note}")
    for warning in warnings:
        print(f"  warning: {warning}")


# tools/gallery.py loads this file for texture() and the sizes above, without running it.
if __name__ == "__main__":
    main()
