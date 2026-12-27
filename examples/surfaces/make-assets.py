#!/usr/bin/env python3
"""Makes this example's level: assets/levels/LVL_Surfaces.glb.

A small yard as Blender would export it, with the four rendering custom properties on
its objects (glTF "extras", which is where Blender's exporter writes them):

    Glow     Blend = "add"        a pane with two materials, added to the wall behind it
    Shade    Blend = "subtract"   a pane taken away from the wall behind it
    Plain    (nothing)            the same pane without the property: it covers the wall
    Water    ScrollU = 0.25       a strip of water: its texture slides across
    Fall     ScrollV = -0.5       a waterfall: its texture slides down
    Beacon   NoFog = 1            a far post the game's fog leaves alone
    Twin     (nothing)            the same post beside it, which fades into the fog
    Wall, Floor

Every material is an Emission shader (black base colour, the colour in "emissive"),
which the converter turns into a baked material: shown as it is, with no light on it.
The water's texture is 16 by 16 texels and every texel says where it is: its red is
its column and its green its row (times 16, plus 8), so the example can read from one
pixel of the screen which texel is under it.

The colours below are the bytes the screen gets (0..255). glTF keeps colours as amounts
of light, so they are written through `light()`; the converter turns them back.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/surfaces/make-assets.py`.
"""
import json, os, struct, zlib

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "levels")
os.makedirs(out, exist_ok=True)

# --- What to change and see. After a change: run this script, then the example.
BLEND_OF_GLOW = "add"
BLEND_OF_SHADE = "subtract"
SCROLL_U_OF_WATER = 0.25  # widths of the texture a second
SCROLL_V_OF_FALL = -0.5  # heights of the texture a second; below zero: downwards
NO_FOG_OF_BEACON = 1

# Colours as the screen shows them.
WALL = (120, 90, 60)
GLOW_LEFT = (60, 50, 120)
GLOW_RIGHT = (90, 30, 10)
SHADE = (50, 40, 30)
PLAIN = (200, 200, 210)
POST = (250, 190, 40)
GROUND = (70, 110, 60)

TEXELS = 16


def light(byte):
    """The amount of light glTF stores for a colour byte of the screen (sRGB)."""
    c = byte / 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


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


def panel(x0, x1, y0, y1):
    """A flat panel that faces +z, from (x0, y0) to (x1, y1); its picture upright on it
    (glTF's v is 0 at the top of a picture)."""
    positions = [(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)]
    uvs = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)]
    return positions, [(0.0, 0.0, 1.0)] * 4, uvs, [(0, 1, 2), (0, 2, 3)]


def lying(half_x, half_z):
    """A flat piece that faces up; the top of its picture is its far edge."""
    positions = [(-half_x, 0.0, -half_z), (half_x, 0.0, -half_z), (-half_x, 0.0, half_z), (half_x, 0.0, half_z)]
    uvs = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
    return positions, [(0.0, 1.0, 0.0)] * 4, uvs, [(0, 2, 1), (1, 2, 3)]


def floor():
    """The ground in pieces of 4 metres: fog is worked out at the corners of triangles,
    so a long triangle would be fogged wrongly in between."""
    positions, triangles = [], []
    for row in range(12):
        z = -1.0 - 4.0 * row
        positions += [(-16.0, 0.0, z), (16.0, 0.0, z)]
        if row:
            at = row * 2
            triangles += [(at - 2, at - 1, at), (at - 1, at + 1, at)]
    return positions, [(0.0, 1.0, 0.0)] * len(positions), [(0.0, 0.0)] * len(positions), triangles


def box(low, high):
    """Positions, normals and triangles of a box, each face with its own four corners."""
    (x0, y0, z0), (x1, y1, z1) = low, high
    faces = [
        ((1, 0, 0), [(x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1)]),
        ((-1, 0, 0), [(x0, y0, z1), (x0, y1, z1), (x0, y1, z0), (x0, y0, z0)]),
        ((0, 1, 0), [(x0, y1, z0), (x0, y1, z1), (x1, y1, z1), (x1, y1, z0)]),
        ((0, -1, 0), [(x0, y0, z1), (x0, y0, z0), (x1, y0, z0), (x1, y0, z1)]),
        ((0, 0, 1), [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]),
        ((0, 0, -1), [(x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0)]),
    ]
    positions, normals, triangles = [], [], []
    for normal, corners in faces:
        base = len(positions)
        positions += corners
        normals += [normal] * 4
        triangles += [(base, base + 1, base + 2), (base, base + 2, base + 3)]
    return positions, normals, [(0.0, 0.0)] * len(positions), triangles


# Materials: (name, colour, whether it has the texture).
MATERIALS = [
    ("Wall", WALL, False),
    ("GlowLeft", GLOW_LEFT, False),
    ("GlowRight", GLOW_RIGHT, False),
    ("Shade", SHADE, False),
    ("Plain", PLAIN, False),
    ("Water", (255, 255, 255), True),
    ("Post", POST, False),
    ("Ground", GROUND, False),
]
material_number = {name: n for n, (name, _, _) in enumerate(MATERIALS)}

# Meshes: (name, [(shape, material)]). A pane is 0.9 m wide and 1.6 m high; the glowing
# one is two halves with a material each, which makes two drawn parts in the game.
MESHES = [
    ("Wall", [(panel(-2.25, 2.25, -1.5, 1.5), "Wall")]),
    ("Glow", [(panel(-0.45, 0.0, -0.8, 0.8), "GlowLeft"), (panel(0.0, 0.45, -0.8, 0.8), "GlowRight")]),
    ("Shade", [(panel(-0.45, 0.45, -0.8, 0.8), "Shade")]),
    ("Plain", [(panel(-0.45, 0.45, -0.8, 0.8), "Plain")]),
    # The water is 2 m across and 3 m long; the fall is 2 m across and 3 m high.
    ("Water", [(lying(1.0, 1.5), "Water")]),
    ("Fall", [(panel(-1.0, 1.0, -1.5, 1.5), "Water")]),
    ("Post", [(box((-0.4, 0.0, -0.4), (0.4, 4.0, 0.4)), "Post")]),
    ("Floor", [(floor(), "Ground")]),
]

# Objects: (name, mesh, place, custom properties).
OBJECTS = [
    ("Wall", "Wall", (-2.75, 2.0, -8.0), {}),
    ("Glow", "Glow", (-3.7, 2.0, -7.0), {"Blend": BLEND_OF_GLOW}),
    ("Shade", "Shade", (-2.5, 2.0, -7.0), {"Blend": BLEND_OF_SHADE}),
    ("Plain", "Plain", (-1.3, 2.0, -7.0), {}),
    ("Water", "Water", (2.5, 0.05, -5.5), {"ScrollU": SCROLL_U_OF_WATER}),
    ("Fall", "Fall", (2.5, 1.5, -7.0), {"ScrollV": SCROLL_V_OF_FALL}),
    ("Beacon", "Post", (0.8, 0.0, -24.0), {"NoFog": NO_FOG_OF_BEACON}),
    ("Twin", "Post", (3.2, 0.0, -24.0), {}),
    ("Floor", "Floor", (0.0, 0.0, 0.0), {}),
]


def build():
    blob = bytearray()
    views, accessors = [], []

    def push(data, count, kind, component, target, extra=None):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), "target": target})
        blob.extend(data)
        accessor = {"bufferView": len(views) - 1, "componentType": component, "count": count, "type": kind}
        accessor.update(extra or {})
        accessors.append(accessor)
        return len(accessors) - 1

    flat = lambda rows: [x for r in rows for x in r]
    meshes, triangle_count = [], 0
    for name, parts in MESHES:
        primitives = []
        for (positions, normals, uvs, triangles), material in parts:
            lo = [min(p[i] for p in positions) for i in range(3)]
            hi = [max(p[i] for p in positions) for i in range(3)]
            attributes = {
                "POSITION": push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": lo, "max": hi}),
                "NORMAL": push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
            }
            if MATERIALS[material_number[material]][2]:
                attributes["TEXCOORD_0"] = push(struct.pack(f"<{len(uvs) * 2}f", *flat(uvs)), len(uvs), "VEC2", 5126, 34962)
            indices = flat(triangles)
            a_idx = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
            primitives.append({"attributes": attributes, "indices": a_idx, "material": material_number[material]})
            triangle_count += len(triangles)
        meshes.append({"name": name, "primitives": primitives})
    mesh_number = {name: n for n, (name, _) in enumerate(MESHES)}

    # The texture whose texels say where they are, kept inside the file as Blender does.
    picture = png(TEXELS, TEXELS, lambda x, y: (x * 16 + 8, y * 16 + 8, 64))
    while len(blob) % 4:
        blob.append(0)
    views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(picture)})
    blob.extend(picture)
    image_view = len(views) - 1

    materials = []
    for name, colour, textured in MATERIALS:
        material = {
            "name": name,
            "pbrMetallicRoughness": {"baseColorFactor": [0.0, 0.0, 0.0, 1.0]},
            "emissiveFactor": [light(c) for c in colour],
        }
        if textured:
            material["emissiveTexture"] = {"index": 0}
        materials.append(material)

    nodes = []
    for name, mesh, place, extras in OBJECTS:
        node = {"name": name, "mesh": mesh_number[mesh], "translation": list(place)}
        if extras:
            node["extras"] = extras
        nodes.append(node)
    doc = {
        "asset": {"version": "2.0", "generator": "examples/surfaces/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": materials,
        "textures": [{"source": 0, "sampler": 0}],
        # Blender's default for an Image Texture: it repeats both ways.
        "samplers": [{"magFilter": 9728, "minFilter": 9728, "wrapS": 10497, "wrapT": 10497}],
        "images": [{"name": "Texels", "bufferView": image_view, "mimeType": "image/png"}],
        "buffers": [{"byteLength": len(blob)}],
        "bufferViews": views,
        "accessors": accessors,
    }
    while len(blob) % 4:
        blob.append(0)
    doc["buffers"][0]["byteLength"] = len(blob)
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    glb = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(blob))
    glb += struct.pack("<I4s", len(text), b"JSON") + text
    glb += struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob)
    path = os.path.join(out, "LVL_Surfaces.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{os.path.relpath(path, here)}: {len(nodes)} objects, {triangle_count} triangles")


build()
