#!/usr/bin/env python3
"""Makes this example's level: assets/levels/LVL_Yard.glb.

A yard, written as Blender's glTF export writes it, custom properties included, so that
the repository needs no modelling program to reproduce it:

  - `Floor`, `Shelter` and `Backstop`: boxes to see, each in one colour;
  - `Ground`, `Shelter.Solid` and `Backstop.Solid`: the same three once more with a
    `ColliderMarker` property: what a rocket stops at and what shelters from a blast
    that asks the walls (not drawn);
  - `Barrel.1`, `Barrel.2`, `Barrel.3`: boxes a metre and a half apart with the
    properties `Health` = 10, `BlastOnDeath` = 2.5 (the radius, metres),
    `BlastDamage` = 30, `BlastKind` = 1 (fire), `BlastKnock` = 4 and `BlastMask` = 6
    (which collider layers the blast hits). The game registers the two that name
    components (`app.property::<Health>("Health")` and
    `app.property::<BlastOnDeath>("BlastOnDeath")`), and each barrel bursts when it
    dies. In Blender: select the object, Object Properties, Custom Properties, New.

Run from anywhere: `python3 examples/blast/make-assets.py`.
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

# What a barrel is, said in Blender: the game's code names none of these numbers.
BARREL = {"Health": 10, "BlastOnDeath": 2.5, "BlastDamage": 30, "BlastKind": 1, "BlastKnock": 4, "BlastMask": 6}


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

    def solid(label, low, high, paint, extras=None, at=None):
        """A box between two corners; with `at`, the corners are from that place."""
        positions, normals, indices = box(low, high)
        flat = lambda rows: [x for row in rows for x in row]
        attributes = {
            "POSITION": push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": list(low), "max": list(high)}),
            "NORMAL": push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
        }
        index = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        meshes.append({"name": label, "primitives": [{"attributes": attributes, "indices": index, "material": paint}]})
        node = {"name": label, "mesh": len(meshes) - 1}
        if at:
            node["translation"] = list(at)
        if extras:
            node["extras"] = extras
        nodes.append(node)

    grass, brick, red = (
        material("Grass", (95, 135, 90)),
        material("Brick", (150, 110, 95)),
        material("Red", (200, 60, 50)),
    )
    # The floor: its top at y = 0.
    floor = ((-14.0, -0.2, -10.0), (17.0, 0.0, 8.0))
    solid("Floor", *floor, grass)
    solid("Ground", *floor, grass, {"ColliderMarker": 1})
    # The wall one dummy of the bomb's stands behind.
    shelter = ((-7.4, 0.0, 0.6), (-5.6, 2.2, 0.9))
    solid("Shelter", *shelter, brick)
    solid("Shelter.Solid", *shelter, brick, {"ColliderMarker": 1})
    # The wall the second rocket flies into: its near face at z = -5.
    backstop = ((13.0, 0.0, -5.3), (15.5, 2.5, -5.0))
    solid("Backstop", *backstop, brick)
    solid("Backstop.Solid", *backstop, brick, {"ColliderMarker": 1})
    # The barrels: a metre tall, standing on the floor, a metre and a half apart.
    for number, x in enumerate((2.0, 3.5, 5.0), 1):
        solid(f"Barrel.{number}", (-0.35, -0.5, -0.35), (0.35, 0.5, 0.35), red, dict(BARREL), (x, 0.5, 5.5))

    doc = {
        "asset": {"version": "2.0", "generator": "examples/blast/make-assets.py"},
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
    print(f"{os.path.relpath(path, here)}: {len(glb):,} bytes")


level("Yard")
