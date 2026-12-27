#!/usr/bin/env python3
"""Makes this example's assets: the walled garden and the five things that live in it.

Everything is written as Blender's glTF export writes it, custom properties included,
and with the properties laid out as the Blender add-on (tools/blender/bevy_ps2_props)
leaves them, so that the repository needs no modelling program to reproduce them. The
shapes are boxes, and all of them are this example's own.

  assets/props/PROP_Gardener.glb   a body, a head, a straw hat and a hoe held out in front
  assets/props/PROP_Beetle.glb     a low dark shell on a lighter body
  assets/props/PROP_Mossling.glb   a green lump with two eyes
  assets/props/PROP_Sporepod.glb   a stalk and a round pale head
  assets/props/PROP_Dewdrop.glb    a small blue drop
  assets/levels/LVL_Garden.glb     the garden, seen from above, 16 metres by 12:

      Floor, Ground      the lawn, drawn, and the same box as the level's collision
      Wall.*             the four walls (the south one has the gate's gap in it) and
                         the hedge inside, each drawn and each part of the collision:
                         they stop the gardener, a thrown jar and a blast
      Gate               `Kind` = "Gate": where the gardener comes back to
      Gardener           `Kind` = "Gardener", `Gate` = "Gate"
      Beetle.A           `Kind` = "Beetle", 2.8 metres north of the gate: every default
                         (6 health, a shell that takes a quarter of a blow)
      Mossling.A, .B     `Kind` = "Mossling"; B stands behind the hedge, 2 metres from A
      Pod.A, .B, .C      `Kind` = "Sporepod", in a row 1.2 metres apart
      Deathcap           `Kind` = "Sporepod" with `Burst` = 5 and `BurstRadius` = 3: one
                         object's own values, enough to kill a gardener who stands by it
      Dew.A              `Kind` = "Dewdrop"
      Burrow             `Spawner` = "Beetle": three beetles in all, two at a time
      Scarecrow          `Kind` = "Scarecrow", and the rules library's own properties
                         beside it, as they are typed in Blender: `Health` = 2,
                         `Team` = 1 (the gardener's side), `DespawnOnDeath` = 0.5,
                         `KnockOnHit` = 1, `Resistance` = 0 with `ResistanceKind` = 1
                         (it does not burn)

Run from anywhere: `python3 examples/thicket/make-assets.py`.
"""
import json, os, struct

here = os.path.dirname(os.path.abspath(__file__))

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


class File:
    """One .glb in the making."""

    def __init__(self):
        self.blob = bytearray()
        self.views, self.accessors, self.meshes, self.materials, self.nodes = [], [], [], [], []
        self.roots = []
        self.paints = {}

    def push(self, data, count, kind, component, target, extra=None):
        while len(self.blob) % 4:
            self.blob.append(0)
        view = {"buffer": 0, "byteOffset": len(self.blob), "byteLength": len(data)}
        if target:
            view["target"] = target
        self.views.append(view)
        self.blob.extend(data)
        accessor = {"bufferView": len(self.views) - 1, "componentType": component, "count": count, "type": kind}
        accessor.update(extra or {})
        self.accessors.append(accessor)
        return len(self.accessors) - 1

    def paint(self, color):
        if color not in self.paints:
            self.materials.append({"name": f"Paint{len(self.materials)}", "pbrMetallicRoughness": {"baseColorFactor": [c / 255 for c in color] + [1.0]}})
            self.paints[color] = len(self.materials) - 1
        return self.paints[color]

    def box_mesh(self, label, low, high, color):
        positions, normals, indices = [], [], []
        for normal, corners in SIDES:
            first = len(positions)
            for pick in corners:
                positions.append(tuple(high[i] if pick[i] else low[i] for i in range(3)))
                normals.append(normal)
            indices += [first, first + 1, first + 2, first, first + 2, first + 3]
        flat = lambda rows: [x for row in rows for x in row]
        attributes = {
            "POSITION": self.push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": list(low), "max": list(high)}),
            "NORMAL": self.push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
        }
        index = self.push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        self.meshes.append({"name": label, "primitives": [{"attributes": attributes, "indices": index, "material": self.paint(color)}]})
        return len(self.meshes) - 1

    def node(self, name, at=None, mesh=None, extras=None, parent=None):
        """An object: an empty, or with `mesh` a mesh object. Returns its number."""
        node = {"name": name}
        if at:
            node["translation"] = list(at)
        if mesh is not None:
            node["mesh"] = mesh
        if extras:
            node["extras"] = extras
        self.nodes.append(node)
        number = len(self.nodes) - 1
        if parent is None:
            self.roots.append(number)
        else:
            self.nodes[parent].setdefault("children", []).append(number)
        return number

    def box(self, name, low, high, color, at=None, extras=None, parent=None):
        return self.node(name, at, self.box_mesh(name, low, high, color), extras, parent)

    def write(self, folder, name):
        doc = {
            "asset": {"version": "2.0", "generator": "examples/thicket/make-assets.py"},
            "scene": 0,
            "scenes": [{"name": name, "nodes": self.roots}],
            "nodes": self.nodes,
            "meshes": self.meshes,
            "materials": self.materials,
            "buffers": [{"byteLength": len(self.blob)}],
            "bufferViews": self.views,
            "accessors": self.accessors,
        }
        text = json.dumps(doc, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        blob = self.blob + b"\0" * (-len(self.blob) % 4)
        glb = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(blob))
        glb += struct.pack("<I4s", len(text), b"JSON") + text
        glb += struct.pack("<I4s", len(blob), b"BIN\0") + bytes(blob)
        out = os.path.join(here, "assets", folder)
        os.makedirs(out, exist_ok=True)
        path = os.path.join(out, name + ".glb")
        with open(path, "wb") as f:
            f.write(glb)
        print(f"{os.path.relpath(path, here)}: {len(glb):,} bytes")


def prop(name, parts):
    """A prop of boxes under one root: each part is (label, low, high, colour)."""
    file = File()
    root = file.node(name)
    for label, low, high, color in parts:
        file.box(f"{name}.{label}", low, high, color, parent=root)
    file.write("props", f"PROP_{name}")


# -- The five things. Each looks along -z, as every figure does. --------------------------
prop("Gardener", [
    ("Body", (-0.25, 0.0, -0.18), (0.25, 0.9, 0.18), (70, 110, 190)),
    ("Head", (-0.17, 0.9, -0.17), (0.17, 1.22, 0.17), (235, 200, 160)),
    ("Hat", (-0.34, 1.22, -0.34), (0.34, 1.3, 0.34), (225, 195, 90)),
    ("Hoe", (0.2, 0.55, -1.15), (0.26, 0.61, -0.18), (150, 110, 70)),
    ("Blade", (0.12, 0.45, -1.25), (0.34, 0.61, -1.15), (190, 195, 200)),
])
prop("Beetle", [
    ("Body", (-0.3, 0.0, -0.4), (0.3, 0.25, 0.4), (120, 90, 60)),
    ("Shell", (-0.36, 0.25, -0.34), (0.36, 0.5, 0.44), (40, 40, 60)),
    ("Head", (-0.16, 0.08, -0.56), (0.16, 0.3, -0.4), (30, 30, 40)),
])
prop("Mossling", [
    ("Body", (-0.4, 0.0, -0.4), (0.4, 0.7, 0.4), (70, 150, 70)),
    ("Tuft", (-0.25, 0.7, -0.25), (0.25, 0.88, 0.25), (110, 190, 90)),
    ("Eye.L", (-0.22, 0.42, -0.44), (-0.08, 0.56, -0.4), (250, 250, 230)),
    ("Eye.R", (0.08, 0.42, -0.44), (0.22, 0.56, -0.4), (250, 250, 230)),
])
prop("Sporepod", [
    ("Stalk", (-0.07, 0.0, -0.07), (0.07, 0.45, 0.07), (150, 170, 110)),
    ("Head", (-0.28, 0.45, -0.28), (0.28, 0.95, 0.28), (225, 215, 170)),
])
prop("Dewdrop", [
    ("Drop", (-0.16, 0.12, -0.16), (0.16, 0.44, 0.16), (120, 190, 250)),
    ("Shine", (-0.06, 0.44, -0.06), (0.06, 0.52, 0.06), (230, 245, 255)),
])

# -- The garden ---------------------------------------------------------------------------
garden = File()
LAWN, STONE, HEDGE = (95, 150, 85), (150, 140, 125), (40, 105, 55)
garden.box("Floor", (-8.0, -0.2, -6.0), (8.0, 0.0, 6.0), LAWN)
garden.box("Ground", (-8.0, -0.2, -6.0), (8.0, 0.0, 6.0), LAWN, extras={"ColliderMarker": 1})
WALLS = [
    ("North", (-8.5, 0.0, -6.5), (8.5, 1.6, -6.0), STONE),
    ("West", (-8.5, 0.0, -6.0), (-8.0, 1.6, 6.0), STONE),
    ("East", (8.0, 0.0, -6.0), (8.5, 1.6, 6.0), STONE),
    # The south wall, with the gate's gap between x = -1 and 1.
    ("South.L", (-8.5, 0.0, 6.0), (-1.0, 1.6, 6.5), STONE),
    ("South.R", (1.0, 0.0, 6.0), (8.5, 1.6, 6.5), STONE),
    # The hedge: a wall inside the garden, with one mossling in front and one behind.
    ("Hedge", (2.5, 0.0, -1.4), (6.0, 1.6, -1.0), HEDGE),
]
for label, low, high, color in WALLS:
    garden.box(f"Wall.{label}", low, high, color)
    garden.box(f"Wall.{label}.Collision", low, high, color, extras={"ColliderMarker": 1})

garden.node("Gate", (0.0, 0.0, 5.0), extras={"Kind": "Gate"})
garden.node("Gardener", (0.0, 0.0, 5.0), extras={"Kind": "Gardener", "Gate": "Gate"})
garden.node("Beetle.A", (0.0, 0.0, 2.2), extras={"Kind": "Beetle"})
garden.node("Mossling.A", (4.2, 0.0, 0.0), extras={"Kind": "Mossling"})
garden.node("Mossling.B", (4.2, 0.0, -2.0), extras={"Kind": "Mossling"})
for label, x in (("A", -3.0), ("B", -4.2), ("C", -5.4)):
    garden.node(f"Pod.{label}", (x, 0.0, 1.0), extras={"Kind": "Sporepod"})
garden.node("Deathcap", (-5.0, 0.0, -3.5), extras={"Kind": "Sporepod", "Burst": 5.0, "BurstRadius": 3.0})
garden.node("Dew.A", (-1.0, 0.0, 3.0), extras={"Kind": "Dewdrop"})
garden.node("Burrow", (7.0, 0.0, 5.0), extras={"Spawner": "Beetle", "SpawnCount": 3, "SpawnEvery": 2.0, "SpawnMaxAlive": 2})
# The scarecrow: a kind that only gives it a shape to be hit by, and beside it the rules
# library's own properties, typed on the object as they are typed in Blender.
garden.box(
    "Scarecrow", (-0.2, 0.0, -0.2), (0.2, 1.5, 0.2), (200, 170, 100), at=(-3.0, 0.0, -4.5),
    extras={"Kind": "Scarecrow", "Health": 2.0, "Team": 1, "DespawnOnDeath": 0.5, "KnockOnHit": 1.0, "Resistance": 0.0, "ResistanceKind": 1},
)
garden.write("levels", "LVL_Garden")
