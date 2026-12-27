#!/usr/bin/env python3
"""Makes this example's level: assets/levels/LVL_Rig.glb.

A floor, a crate, a gallows, two posts and a rail, written as Blender's glTF export
writes them, custom properties included, so that the repository needs no modelling
program to reproduce them:

  - `Floor`, `Crate`, `Gallows.Post`, `Gallows.Arm`, `Post.A`, `Post.B`, `Rail`: boxes
    to see, each in one colour;
  - `Ground` and `Crate.Solid`: the floor and the crate once more with a
    `ColliderMarker` property: what a rope with `collide` on lies on (not drawn);
  - `Bell rope`: an empty at the end of the gallows' arm with the properties
    `Rope` = 3.5 (metres), `RopeSegments` = 14 and `RopeRadius` = 0.05. The game
    registers the property (`app.property::<Rope>("Rope")`) and the object becomes a
    rope that hangs from where the empty is. In Blender: select the object, Object
    Properties, Custom Properties, New, and name it `Rope`.

Run from anywhere: `python3 examples/rope/make-assets.py`.
"""
import json, os, struct

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "levels")
os.makedirs(out, exist_ok=True)

# The six sides of a box: the normal, and the four corners as (x, y, z) picks of low (0)
# or high (1), counter-clockwise seen from outside.
SIDES = [
    ((1, 0, 0), [(1, 0, 1), (1, 0, 0), (1, 1, 0), (1, 1, 1)]),
    ((-1, 0, 0), [(0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 1, 0)]),
    ((0, 1, 0), [(0, 1, 1), (1, 1, 1), (1, 1, 0), (0, 1, 0)]),
    ((0, -1, 0), [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)]),
    ((0, 0, 1), [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)]),
    ((0, 0, -1), [(1, 0, 0), (0, 0, 0), (0, 1, 0), (1, 1, 0)]),
]


def box(low, high):
    """Corners, normals and triangles of a box between two corners."""
    positions, normals, indices = [], [], []
    for normal, corners in SIDES:
        first = len(positions)
        for pick in corners:
            positions.append(tuple(high[i] if pick[i] else low[i] for i in range(3)))
            normals.append(normal)
        indices += [first, first + 1, first + 2, first, first + 2, first + 3]
    return positions, normals, indices



def level(name):
    """Writes LVL_<name>.glb."""
    blob = bytearray()
    views, accessors, meshes, materials, nodes = [], [], [], [], []

    def push(data, count, kind, component, target, extra=None):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data), "target": target})
        blob.extend(data)
        accessor = {"bufferView": len(views) - 1, "componentType": component, "count": count, "type": kind}
        accessor.update(extra or {})
        accessors.append(accessor)
        return len(accessors) - 1

    def material(label, color):
        materials.append({"name": label, "pbrMetallicRoughness": {"baseColorFactor": [c / 255 for c in color] + [1.0]}})
        return len(materials) - 1

    def solid(label, low, high, paint, extras=None):
        positions, normals, indices = box(low, high)
        flat = lambda rows: [x for row in rows for x in row]
        attributes = {
            "POSITION": push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": list(low), "max": list(high)}),
            "NORMAL": push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
        }
        index = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        meshes.append({"name": label, "primitives": [{"attributes": attributes, "indices": index, "material": paint}]})
        node = {"name": label, "mesh": len(meshes) - 1}
        if extras:
            node["extras"] = extras
        nodes.append(node)

    wood, stone, steel, grass = (
        material("Wood", (150, 110, 70)),
        material("Stone", (120, 120, 130)),
        material("Steel", (90, 100, 120)),
        material("Grass", (80, 130, 85)),
    )
    # The floor: eighteen metres wide, nine deep, its top at y = 0.
    solid("Floor", (-9.0, -0.2, -4.0), (9.0, 0.0, 5.0), grass)
    solid("Ground", (-9.0, -0.2, -4.0), (9.0, 0.0, 5.0), grass, {"ColliderMarker": 1})
    # The crate the loose rope falls over: 1.2 m each way, near the camera.
    solid("Crate", (-2.1, 0.0, 2.0), (-0.9, 1.2, 3.2), wood)
    solid("Crate.Solid", (-2.1, 0.0, 2.0), (-0.9, 1.2, 3.2), wood, {"ColliderMarker": 1})
    # The gallows the bell rope hangs from, and the rope itself: an empty with `Rope`.
    solid("Gallows.Post", (-7.6, 0.0, -0.2), (-7.2, 5.0, 0.2), wood)
    solid("Gallows.Arm", (-7.6, 4.8, -0.2), (-5.3, 5.0, 0.2), wood)
    nodes.append(
        {
            "name": "Bell rope",
            "translation": [-5.5, 4.8, 0.0],
            "extras": {"Rope": 3.5, "RopeSegments": 14, "RopeRadius": 0.05},
        }
    )
    # The two posts the cable runs between (the game pins it to their tops).
    solid("Post.A", (-3.7, 0.0, -0.2), (-3.3, 3.0, 0.2), stone)
    solid("Post.B", (0.3, 0.0, -0.2), (0.7, 3.0, 0.2), stone)
    # The rail the trolley runs under.
    solid("Rail", (2.0, 5.5, -0.1), (8.0, 5.7, 0.1), steel)

    doc = {
        "asset": {"version": "2.0", "generator": "examples/rope/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": materials,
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
    path = os.path.join(out, f"LVL_{name}.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{path}: {len(glb):,} bytes")


level("Rig")
