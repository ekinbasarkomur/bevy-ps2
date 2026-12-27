#!/usr/bin/env python3
"""Makes this example's prop: assets/props/PROP_Urns.glb.

Four urns, the same shape four times: a surface turned about its upright axis, 4,032
triangles, with one 512x512 texture of thousands of colours. Each is an object with a
mesh of its own, as four separate objects are in Blender. They differ only in their
custom properties (Object Properties → Custom Properties in Blender; "extras" in the
file), which are settings for the converter (tools/lod.py, docs/lod.md):

  - `UrnTop`: `LodTopTriangles` = 1500 (a count), `LodTopTexture` = 64, `LodLevels` = 0.
    Only its top version is set: 1,500 triangles and a texture of 64x64.
  - `UrnLevels`: `LodLevels` = 2, `LodTextures` = [64, 16], `LodColours` = [32, 4].
    Two coarser versions, with textures of 64x64 in 32 colours and 16x16 in 4.
  - `UrnPlain`: no properties. The game's `assets/lod.toml` says what it becomes:
    600 triangles and one coarser version.
  - `UrnKept`: `NoAutoLod` = on. Nothing automatic: it stays as it is here, while
    `UrnPlain`, its twin, is cut down.

What each one lacks comes from `assets/lod.toml` and then from the engine's defaults.
Change a value in `URNS` below, run this script and the example again, and the numbers
on screen change with it.
Run from anywhere: `python3 examples/lod-props/make-assets.py`.
"""
import json, math, os, struct, zlib

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "props")
os.makedirs(out, exist_ok=True)

# Each urn: its name, where it stands (metres along x) and its custom properties, as
# Blender exports them: a whole number is an Int, a list a Float Array, True a Boolean.
URNS = [
    ("UrnTop", -1.8, {"LodTopTriangles": 1500, "LodTopTexture": 64, "LodLevels": 0}),
    ("UrnLevels", -0.6, {"LodLevels": 2, "LodTextures": [64.0, 16.0], "LodColours": [32.0, 4.0]}),
    ("UrnPlain", 0.6, {}),
    ("UrnKept", 1.8, {"NoAutoLod": True}),
]
# The urn's shape: rows of corners up it, and corners round it. 42 x 48 x 2 = 4,032 triangles.
RINGS, SEGMENTS = 42, 48
SIDE = 512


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


def glaze(x, y):
    """The urn's texture: eight bands up it, each a different colour that changes
    round the urn, with a pale stripe and a row of dark diamonds. Thousands of colours."""
    u, v = x / SIDE, y / SIDE
    band = int(v * 8)
    turn = 0.5 + 0.5 * math.sin(2 * math.pi * (u * 3 + band / 8))
    r = int(70 + 22 * band + 60 * turn)
    g = int(200 - 18 * band - 80 * turn * (band % 2))
    b = int(60 + 150 * turn * ((band + 1) % 2) + 8 * band)
    if 0.48 < v < 0.52:
        r, g, b = 244, 238, 220
    if abs((u * 12) % 1 - 0.5) + abs((v - 0.3125) * 16) < 0.35:
        r, g, b = 40, 30, 60
    return tuple(max(0, min(255, c)) for c in (r, g, b))


def lathe(rings, segments, radius_at, height):
    """A surface turned about y: `radius_at(t)` for t from 0 (bottom) to 1 (top). The
    column of corners at angle 2π repeats the one at 0 with u = 1 (the texture's seam).
    Returns positions, normals, uvs and triangles."""
    positions, uvs, indices = [], [], []
    for r in range(rings + 1):
        t = r / rings
        for s in range(segments + 1):
            angle = 2 * math.pi * (s % segments) / segments
            radius = radius_at(t)
            positions.append((round(radius * math.cos(angle), 5), round(height * t, 5), round(-radius * math.sin(angle), 5)))
            uvs.append((s / segments, 1.0 - t))
    row = segments + 1
    for r in range(rings):
        for s in range(segments):
            a, b = r * row + s, r * row + s + 1
            c, d = a + row, b + row
            indices += [a, b, d, a, d, c]
    # Smooth normals: each corner's is the sum of its triangles' at that place.
    total = {}
    for i in range(0, len(indices), 3):
        a, b, c = (positions[w] for w in indices[i : i + 3])
        e = [b[k] - a[k] for k in range(3)]
        f = [c[k] - a[k] for k in range(3)]
        n = (e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0])
        for w in indices[i : i + 3]:
            s = total.setdefault(positions[w], [0.0, 0.0, 0.0])
            for k in range(3):
                s[k] += n[k]
    normals = []
    for p in positions:
        n = total[p]
        length = math.sqrt(sum(c * c for c in n)) or 1.0
        normals.append(tuple(round(c / length, 5) for c in n))
    return positions, normals, uvs, indices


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

    # A foot, a wide belly, a narrow neck and a lip: 1.4 m tall.
    profile = lambda t: 0.16 + 0.34 * math.sin(math.pi * min(1.0, t * 1.25)) ** 2 + 0.1 * max(0.0, t - 0.8) / 0.2
    positions, normals, uvs, indices = lathe(RINGS, SEGMENTS, profile, 1.4)
    lo = [min(p[i] for p in positions) for i in range(3)]
    hi = [max(p[i] for p in positions) for i in range(3)]
    # The four meshes are the same numbers, so the file stores them once: each mesh
    # points at the same data. (Blender would store it four times; the converter reads
    # the same either way. They must be four meshes, not one used four times: objects
    # that share a mesh share what the converter makes of it.)
    attributes = {
        "POSITION": push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": lo, "max": hi}),
        "NORMAL": push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
        "TEXCOORD_0": push(struct.pack(f"<{len(uvs) * 2}f", *flat(uvs)), len(uvs), "VEC2", 5126, 34962),
    }
    index = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
    print(f"  each urn: {len(positions)} corners, {len(indices) // 3} triangles, texture {SIDE}x{SIDE}")

    picture = png(SIDE, SIDE, glaze)
    while len(blob) % 4:
        blob.append(0)
    views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(picture)})
    blob.extend(picture)
    image_view = len(views) - 1

    meshes, nodes = [], []
    for name, x, properties in URNS:
        meshes.append({"name": name, "primitives": [{"attributes": dict(attributes), "indices": index, "material": 0}]})
        node = {"name": name, "mesh": len(meshes) - 1, "translation": [x, 0.0, 0.0]}
        if properties:
            node["extras"] = properties
        nodes.append(node)
        print(f"  {name}: {properties or 'no properties'}")
    doc = {
        "asset": {"version": "2.0", "generator": "examples/lod-props/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [
            {"name": "Glaze", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1], "baseColorTexture": {"index": 0}}},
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
    path = os.path.join(out, "PROP_Urns.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{os.path.relpath(path, os.path.dirname(os.path.dirname(here)))}: {len(glb):,} bytes")


build()
