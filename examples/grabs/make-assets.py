#!/usr/bin/env python3
"""Makes this example's level: assets/levels/LVL_Grabs.glb (what is drawn) and
assets/collision/COL_Grabs.glb (what is collided with, where the asset converter finds
the grab points).

A yard as Blender would export it. The six things in it stand in a row, left to right;
each is once in the `LVL_Grabs` collection and once, as a copy, in `COL_Grabs`. The
copies in `COL_Grabs` carry the custom properties (glTF "extras", which is where
Blender's exporter writes them):

    in LVL_Grabs   in COL_Grabs      custom properties      shape
    Block          Block.001         (none)                 a box 2 x 1.1 x 2 m
    BlockNoGrab    BlockNoGrab.001   NoGrab = on            the same box
    BlockOff       BlockOff.001      NoGrab = off           the same box (the tick box is there, unticked)
    PlankLedge     PlankLedge.001    Ledge = on             one face 2 x 2 m, 2 m up
    Plank          Plank.001         (none)                 the same face
    PlankBoth      PlankBoth.001     Ledge = on, NoGrab = on  the same face
    Ground         Ground.001        (none)                 one face 26 x 16 m

A box has a top that meets four walls below it: those four edges are grab points by the
converter's usual rule, unless the object says `NoGrab`. A plank is a single face with
nothing below its edges: none of them is a grab point, unless the object says `Ledge`.

Every object's origin is on the ground under its middle; the example reads the places
back from the entities, not from here. Change a property, a height or a place below, run
this script and then the example, and the yellow bars on the edges change with it.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/grabs/make-assets.py`.
"""
import json, os, struct

here = os.path.dirname(os.path.abspath(__file__))

# A block: metres across, high and deep. The example's BLOCK is the same.
BLOCK = (2.0, 1.1, 2.0)
# A plank: metres across and deep, and how high it hangs. The example's PLANK is the same.
PLANK = (2.0, 2.0, 2.0)

# (name, x of its middle, mesh, the custom properties of its copy in COL_Grabs)
OBJECTS = [
    ("Block", -8.75, "Block", {}),
    ("BlockNoGrab", -5.25, "Block", {"NoGrab": True}),
    ("BlockOff", -1.75, "Block", {"NoGrab": False}),
    ("PlankLedge", 1.75, "Plank", {"Ledge": True}),
    ("Plank", 5.25, "Plank", {}),
    ("PlankBoth", 8.75, "Plank", {"Ledge": True, "NoGrab": True}),
]


def box(low, high):
    """Positions, normals and triangles of a box, each face with its own four corners
    (as Blender exports a flat-shaded cube). The corners of neighbouring faces are at the
    same places, which is how the converter knows that the top and a side share an edge."""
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


def face(x0, x1, y, z0, z1):
    """One level face looking up: a plane, as Add > Mesh > Plane makes it."""
    positions = [(x0, y, z0), (x0, y, z1), (x1, y, z1), (x1, y, z0)]
    return positions, [(0, 1, 0)] * 4, [(0, 1, 2), (0, 2, 3)]


(bw, bh, bd), (pw, ph, pd) = BLOCK, PLANK
# (mesh name, shape, material)
MESHES = [
    ("Block", box((-bw / 2, 0.0, -bd / 2), (bw / 2, bh, bd / 2)), 0),
    ("Plank", face(-pw / 2, pw / 2, ph, -pd / 2, pd / 2), 1),
    ("Ground", face(-13.0, 13.0, 0.0, -8.0, 8.0), 2),
]
MATERIALS = [
    ("Stone", [0.42, 0.44, 0.5, 1.0]),
    ("Wood", [0.4, 0.26, 0.16, 1.0]),
    ("Grass", [0.2, 0.36, 0.2, 1.0]),
]


def write(folder, stem, nodes):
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
    doc = {
        "asset": {"version": "2.0", "generator": "examples/grabs/make-assets.py"},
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
    os.makedirs(os.path.join(here, "assets", folder), exist_ok=True)
    path = os.path.join(here, "assets", folder, stem + ".glb")
    with open(path, "wb") as f:
        f.write(glb)
    marked = sum(1 for n in nodes if n.get("extras"))
    print(f"{os.path.relpath(path, here)}: {len(nodes)} objects, {marked} with custom properties")


mesh_number = {name: n for n, (name, _, _) in enumerate(MESHES)}


def nodes(collision):
    """The objects of one collection. The copies in COL_Grabs have Blender's name for a
    copy (`.001`) and the custom properties; the ones in LVL_Grabs have none."""
    out = []
    for name, x, mesh, extras in OBJECTS + [("Ground", 0.0, "Ground", {})]:
        node = {"name": name + ".001" if collision else name, "mesh": mesh_number[mesh], "translation": [x, 0.0, 0.0]}
        if collision and extras:
            node["extras"] = extras
        out.append(node)
    return out


write("levels", "LVL_Grabs", nodes(False))
write("collision", "COL_Grabs", nodes(True))
