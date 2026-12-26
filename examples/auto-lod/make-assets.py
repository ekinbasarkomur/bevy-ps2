#!/usr/bin/env python3
"""Makes this example's high-detail model: assets/props/PROP_Statue.glb.

Three objects, far over what a PS2 should draw of one thing, made here so that the
repository needs no modelling program to reproduce them:

  - `Statue`: a vase-like shape turned about its upright axis, with bumps all round it,
    about 20,000 triangles, and a 512x512 texture of colour bands with thousands of
    colours. No custom properties: the game's `assets/lod.toml` says what it becomes.
  - `Column`: a fluted column of 3,840 triangles in one colour, with custom
    properties `LodLevels` = 2, `LodTriangles` = [0.25, 0.01] and `LodDistances` =
    [10, 20] (one object's settings, over the game's).
  - `Column_LOD1`: a plain 16-sided column made by hand (128 triangles), with
    `LodDistance` = 10. Made by hand wins: the converter leaves `Column` and
    `Column_LOD1` as they are and makes only `Column_LOD2`.

The converter (tools/gltf2scene.py with tools/lod.py) turns this into the top versions
and the coarser `_LOD` versions when the example is built.
Run from anywhere: `python3 examples/auto-lod/make-assets.py`.
"""
import json, math, os, struct, zlib

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "props")
os.makedirs(out, exist_ok=True)


def png(width, height, pixel):
    """A PNG file (8-bit RGB) of `pixel(x, y) -> (r, g, b)`."""
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        for x in range(width):
            rows.extend(pixel(x, y))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


def band(x, y):
    """The statue's texture: warm bands up the statue, a cool stripe round it, and a
    gentle gradient across, so that it has thousands of colours."""
    u, v = x / 512.0, y / 512.0
    level = int(v * 8) % 2
    r = int(150 + 90 * u) if level else int(60 + 40 * u)
    g = int(90 + 120 * v) if level else int(120 + 60 * (1 - v))
    b = 70 if level else int(160 + 80 * u)
    if 0.45 < v < 0.52:
        r, g, b = 240, 240, 230
    return (min(255, r), min(255, g), min(255, b))


def lathe(rings, segments, radius_at, bump=None, height=2.0):
    """A surface turned about y: `radius_at(t)` for t from 0 (bottom) to 1 (top), with
    `bump(t, angle)` added. The column of corners at angle 2π repeats the one at 0 with
    u = 1 (the texture's seam). Returns positions, uvs and triangles."""
    positions, uvs, indices = [], [], []
    for r in range(rings + 1):
        t = r / rings
        for s in range(segments + 1):
            angle = 2 * math.pi * (s % segments) / segments
            radius = radius_at(t) + (bump(t, angle) if bump else 0.0)
            positions.append((round(radius * math.cos(angle), 5), round(height * t, 5), round(-radius * math.sin(angle), 5)))
            uvs.append((s / segments, 1.0 - t))
    row = segments + 1
    for r in range(rings):
        for s in range(segments):
            a, b = r * row + s, r * row + s + 1
            c, d = a + row, b + row
            indices += [a, b, d, a, d, c]
    return positions, uvs, indices


def smooth_normals(positions, indices):
    """Each corner's normal: the sum of its triangles' at that place (corners on the
    seam share it), made one long."""
    total = {}
    for i in range(0, len(indices), 3):
        a, b, c = (positions[w] for w in indices[i : i + 3])
        u = [b[k] - a[k] for k in range(3)]
        v = [c[k] - a[k] for k in range(3)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        for w in indices[i : i + 3]:
            s = total.setdefault(positions[w], [0.0, 0.0, 0.0])
            for k in range(3):
                s[k] += n[k]
    out = []
    for p in positions:
        n = total.get(p, [0.0, 1.0, 0.0])
        length = math.sqrt(sum(c * c for c in n)) or 1.0
        out.append(tuple(round(c / length, 5) for c in n))
    return out


def build():
    blob = bytearray()
    views, accessors = [], []

    def push(data, count, kind, component, target=None, extra=None):
        while len(blob) % 4:
            blob.append(0)
        view = {"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)}
        if target:
            view["target"] = target
        views.append(view)
        blob.extend(data)
        accessor = {"bufferView": len(views) - 1, "componentType": component, "count": count, "type": kind}
        accessor.update(extra or {})
        accessors.append(accessor)
        return len(accessors) - 1

    flat = lambda rows: [x for r in rows for x in r]

    def mesh(name, positions, indices, material, uvs=None):
        normals = smooth_normals(positions, indices)
        lo = [min(p[i] for p in positions) for i in range(3)]
        hi = [max(p[i] for p in positions) for i in range(3)]
        attributes = {
            "POSITION": push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": lo, "max": hi}),
            "NORMAL": push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
        }
        if uvs:
            attributes["TEXCOORD_0"] = push(struct.pack(f"<{len(uvs) * 2}f", *flat(uvs)), len(uvs), "VEC2", 5126, 34962)
        index = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        print(f"  {name}: {len(positions)} corners, {len(indices) // 3} triangles")
        return {"name": name, "primitives": [{"attributes": attributes, "indices": index, "material": material}]}

    # The statue: a vase turned about y, 1.6 m tall, with bumps all round.
    profile = lambda t: 0.25 + 0.3 * math.sin(math.pi * (0.15 + 0.8 * t)) ** 2 + 0.06 * math.sin(9 * t)
    bumps = lambda t, angle: 0.035 * math.sin(8 * angle) * math.sin(math.pi * 6 * t)
    statue = lathe(70, 144, profile, bumps, height=1.6)
    # The column: 24 flutes, 2.4 m tall.
    flutes = lambda t, angle: 0.02 * math.cos(24 * angle)
    column = lathe(40, 24 * 2, lambda t: 0.22, flutes, height=2.4)
    # Its coarser version, made by hand: 16 plain sides.
    plain = lathe(4, 16, lambda t: 0.22, None, height=2.4)

    picture = png(512, 512, band)
    while len(blob) % 4:
        blob.append(0)
    views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(picture)})
    blob.extend(picture)
    image_view = len(views) - 1

    meshes = [
        mesh("Statue", statue[0], statue[2], 0, statue[1]),
        mesh("Column", column[0], column[2], 1),
        mesh("Column_LOD1", plain[0], plain[2], 1),
    ]
    nodes = [
        {"name": "Statue", "mesh": 0},
        {
            "name": "Column",
            "mesh": 1,
            "translation": [1.6, 0.0, 0.0],
            "extras": {"LodLevels": 2, "LodTriangles": [0.25, 0.01], "LodDistances": [10.0, 20.0]},
        },
        {"name": "Column_LOD1", "mesh": 2, "translation": [1.6, 0.0, 0.0], "extras": {"LodDistance": 10.0}},
    ]
    doc = {
        "asset": {"version": "2.0", "generator": "examples/auto-lod/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": [0, 1, 2]}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [
            {"name": "Glaze", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1], "baseColorTexture": {"index": 0}}},
            {"name": "Stone", "pbrMetallicRoughness": {"baseColorFactor": [0.6, 0.55, 0.5, 1.0]}},
        ],
        "textures": [{"source": 0}],
        "images": [{"bufferView": image_view, "mimeType": "image/png"}],
        "buffers": [{"byteLength": len(blob)}],
        "bufferViews": views,
        "accessors": accessors,
    }
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    while len(blob) % 4:
        blob.append(0)
    glb = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(blob))
    glb += struct.pack("<I4s", len(text), b"JSON") + text
    glb += struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob)
    path = os.path.join(out, "PROP_Statue.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{path}: {len(glb):,} bytes")


build()
