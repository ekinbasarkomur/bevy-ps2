#!/usr/bin/env python3
"""Makes this example's two levels: assets/levels/LVL_Hall.glb and LVL_Yard.glb.

Each level is a floor, a doorway at its far end and a few empties, written as Blender's
glTF export writes them, custom properties included, so that the repository needs no
modelling program to reproduce them:

  - `Floor`, `Post.L`, `Post.R`, `Lintel`: boxes to see, each in one colour;
  - `Ground`: the floor once more with a `ColliderMarker` property: what the character
    walks on (not drawn);
  - `Door`: an empty in the doorway, six metres wide, with the properties
    `Trigger` = 1, `LevelExit` = the other level's name and `SpawnAt` = the name of
    the spawn point to arrive at there;
  - empties with a `SpawnPoint` property whose text is the spawn point's name.

The hall's door leads to the yard's spawn point "from hall", the yard's door to the
hall's "from yard". The hall also has "start", where the game begins; the yard has a
spawn point "well" first in the file, which no door names.

Run from anywhere: `python3 examples/doors/make-assets.py`.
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


def level(name, floor_color, frame_color, door, spawns):
    """Writes LVL_<name>.glb. `door` is (level, spawn point) it leads to; `spawns` is a
    list of (name, (x, y, z))."""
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

    floor, frame = material("Floor", floor_color), material("Frame", frame_color)
    # The floor: eight metres wide, fourteen long, its top at y = 0.
    solid("Floor", (-4.0, -0.2, -7.0), (4.0, 0.0, 7.0), floor)
    solid("Ground", (-4.0, -0.2, -7.0), (4.0, 0.0, 7.0), floor, {"ColliderMarker": 1})
    # The doorway at the far end (z = -5): two posts and a lintel.
    solid("Post.L", (-3.4, 0.0, -5.2), (-3.0, 2.6, -4.8), frame)
    solid("Post.R", (3.0, 0.0, -5.2), (3.4, 2.6, -4.8), frame)
    solid("Lintel", (-3.4, 2.6, -5.2), (3.4, 3.0, -4.8), frame)
    # The door itself: an empty is a trigger one metre each way from its middle, and its
    # scale stretches that: six metres wide, two high, 0.8 deep.
    nodes.append(
        {
            "name": "Door",
            "translation": [0.0, 1.0, -5.0],
            "scale": [3.0, 1.0, 0.4],
            "extras": {"Trigger": 1, "LevelExit": door[0], "SpawnAt": door[1]},
        }
    )
    for label, place in spawns:
        nodes.append({"name": "Spawn." + label.replace(" ", "_"), "translation": list(place), "extras": {"SpawnPoint": label}})

    doc = {
        "asset": {"version": "2.0", "generator": "examples/doors/make-assets.py"},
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


level(
    "Hall",
    (150, 120, 95),
    (95, 70, 55),
    ("Yard", "from hall"),
    [("start", (0.0, 0.0, 4.0)), ("from yard", (2.0, 0.0, 3.0))],
)
level(
    "Yard",
    (95, 150, 90),
    (150, 150, 160),
    ("Hall", "from yard"),
    [("well", (3.0, 0.0, 0.0)), ("from hall", (-2.0, 0.0, 3.0))],
)
