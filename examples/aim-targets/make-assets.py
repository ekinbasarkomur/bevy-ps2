#!/usr/bin/env python3
"""Makes this example's level: assets/levels/LVL_Range.glb.

A shooting range as Blender would export it, with custom properties on its objects
(glTF "extras", which is where Blender's exporter writes them):

    Left         AimTarget = on, AimHeight = 1.6        an ordinary target, to the left
    TwinA, TwinB AimTarget = on, AimHeight = 1.6        two equal targets side by side
    Grunt        AimTarget = on, AimHeight = 1.6        an ordinary target ...
    Boss         AimTarget = 3, AimHeight = 1.6,        ... and, just beside it, one with
                 Points = 500, Team = "red"             a higher priority and values
    Decoy        Points = 10                            looks like a target, is not one
    Floor

Every figure is a post with a head; its origin is at its feet and the head's middle is
1.6 m up (hence AimHeight). Each stands `DISTANCE` metres from the player's eye at the
angle given (radians of yaw: 0 straight ahead along -z, more to the left), which the
example reads back from the entities, not from here.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/aim-targets/make-assets.py`.
"""
import json, math, os, struct

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "levels")
os.makedirs(out, exist_ok=True)

# (name, yaw in radians, distance in metres, mesh, custom properties)
FIGURES = [
    ("Left", 0.50, 10.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("TwinA", -0.27, 12.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("TwinB", -0.33, 12.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("Grunt", 1.20, 9.0, "Figure", {"AimTarget": True, "AimHeight": 1.6}),
    ("Boss", 1.14, 14.0, "Boss", {"AimTarget": 3, "AimHeight": 1.6, "Points": 500, "Team": "red"}),
    ("Decoy", -0.90, 10.0, "Decoy", {"Points": 10}),
]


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
    return positions, normals, triangles


def boxes(*parts):
    positions, normals, triangles = [], [], []
    for low, high in parts:
        p, n, t = box(low, high)
        base = len(positions)
        positions += p
        normals += n
        triangles += [tuple(i + base for i in tri) for tri in t]
    return positions, normals, triangles


FIGURE = boxes(((-0.08, 0.0, -0.08), (0.08, 1.3, 0.08)), ((-0.3, 1.3, -0.3), (0.3, 1.9, 0.3)))
FLOOR = boxes(((-20.0, -0.2, -20.0), (20.0, 0.0, 4.0)))
# (mesh name, shape, material)
MESHES = [("Figure", FIGURE, 0), ("Boss", FIGURE, 1), ("Decoy", FIGURE, 2), ("Floor", FLOOR, 3)]
MATERIALS = [
    ("Grey", [0.85, 0.85, 0.85, 1.0]),
    ("Red", [0.8, 0.15, 0.12, 1.0]),
    ("Brown", [0.45, 0.32, 0.2, 1.0]),
    ("Grass", [0.35, 0.5, 0.28, 1.0]),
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
    meshes = []
    for name, (positions, normals, triangles), material in MESHES:
        lo = [min(p[i] for p in positions) for i in range(3)]
        hi = [max(p[i] for p in positions) for i in range(3)]
        a_pos = push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": lo, "max": hi})
        a_nrm = push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962)
        indices = flat(triangles)
        a_idx = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        meshes.append({"name": name, "primitives": [{"attributes": {"POSITION": a_pos, "NORMAL": a_nrm}, "indices": a_idx, "material": material}]})
    mesh_number = {name: n for n, (name, _, _) in enumerate(MESHES)}

    nodes = []
    for name, yaw, distance, mesh, extras in FIGURES:
        place = [-math.sin(yaw) * distance, 0.0, -math.cos(yaw) * distance]
        nodes.append({"name": name, "mesh": mesh_number[mesh], "translation": place, "extras": extras})
    nodes.append({"name": "Floor", "mesh": mesh_number["Floor"]})
    doc = {
        "asset": {"version": "2.0", "generator": "examples/aim-targets/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [{"name": n, "pbrMetallicRoughness": {"baseColorFactor": c}} for n, c in MATERIALS],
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
    path = os.path.join(out, "LVL_Range.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{os.path.relpath(path, here)}: {len(nodes)} objects, {sum(len(m[1][2]) for m in MESHES)} triangles")


build()
