#!/usr/bin/env python3
"""Makes this example's assets: a yard, a second level with mistakes in it, and two props.

Everything is written as Blender's glTF export writes it, custom properties included, and
with the properties laid out as the Blender add-on (tools/blender/bevy_ps2_props) leaves
them, so that the repository needs no modelling program to reproduce them:

  assets/props/PROP_Lamp.glb    a post and a head under an empty `Lamp`, the prop's
                                root, with `Kind` = "Lamp" and `Brightness` = 2: the
                                value of every copy that does not say otherwise.
  assets/props/PROP_Bot.glb     the figure a guard looks like (its kind loads it).
  assets/levels/LVL_Yard.glb    a floor to walk on, three posts, and:
      Guard      `Kind` = "Guard", `Speed` = 3, `Round` = the three posts' names
      Crate.001  `Kind` = "Crate" and nothing else: every default
      Crate.002  `Kind` = "Crate", `Weight` = 40, `Contents` = "coin, key", `Points` = 50
      Lamp.A     a collection instance of PROP_Lamp, as Blender exports one: an empty
                 with `PropSpawn` = "Lamp" and a copy of the prop's objects under it
                 (which the converter leaves out). Changes nothing.
      Lamp.B     the same, with `Brightness` = 3.5 and a `Tint`: this copy's own values
      Lamp.C     a box in the level itself with `Kind` = "Lamp": the kind's defaults
      Door       `Kind` = "Door", `Opens` = "Lamp.B" (another object), `Open` = on
      Nest       `Spawner` = "Guard" with its count, pace and limit, and `Speed` = 1.5
                 for the guards it makes
  assets/levels/LVL_Wrong.glb   objects with a mistake each, for the converter to catch:
      Ghost      `Kind` = "Gost" (no such kind)
      Lamp.Typo  `Brightnes` = 3 (a misspelt name: the default is used)
      Lamp.Far   `Brightness` = 9 (outside 0 to 4)
      Crate.Odd  `Weight` = "heavy" (text where a number belongs)
      Old        `WalkSpeed` = 2 (what `Speed` was called before)

Run from anywhere: `python3 examples/workflow/make-assets.py`.
"""
import json, math, os, struct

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
        self.views.append({"buffer": 0, "byteOffset": len(self.blob), "byteLength": len(data), "target": target})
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
            "asset": {"version": "2.0", "generator": "examples/workflow/make-assets.py"},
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


POST, HEAD = (70, 70, 80), (255, 255, 255)


def lamp_parts(file, parent=None):
    """The lamp's objects: its root (an empty with the kind and one value of its own)
    and under it the post and the head. Returns the root's number."""
    root = file.node("Lamp", extras={"Kind": "Lamp", "Brightness": 2.0}, parent=parent)
    if "post" not in file.paints:
        file.paints["post"] = file.box_mesh("Lamp.Post", (-0.08, 0.0, -0.08), (0.08, 1.8, 0.08), POST)
        file.paints["head"] = file.box_mesh("Lamp.Head", (-0.22, 1.8, -0.22), (0.22, 2.2, 0.22), HEAD)
    file.node("Lamp.Post", mesh=file.paints["post"], parent=root)
    file.node("Lamp.Head", mesh=file.paints["head"], parent=root)
    return root


def lamp_copy(file, name, at, extras):
    """A collection instance of PROP_Lamp as Blender exports it: an empty with its own
    place and properties, and a whole copy of the collection under it."""
    marker = file.node(name, at, extras=dict({"PropSpawn": "Lamp"}, **extras))
    lamp_parts(file, marker)


# -- The props ---------------------------------------------------------------------------
lamp = File()
lamp_parts(lamp)
lamp.write("props", "PROP_Lamp")

bot = File()
body = bot.box("Bot", (-0.3, 0.2, -0.2), (0.3, 1.3, 0.2), (200, 70, 60))
bot.box("Bot.Head", (-0.2, 1.3, -0.2), (0.2, 1.7, 0.2), (250, 220, 180), parent=body)
bot.box("Bot.Nose", (-0.05, 1.45, -0.32), (0.05, 1.55, -0.2), (60, 60, 70), parent=body)
bot.write("props", "PROP_Bot")

# -- The yard ----------------------------------------------------------------------------
yard = File()
yard.box("Floor", (-9.0, -0.2, -7.0), (9.0, 0.0, 7.0), (95, 140, 90))
yard.box("Ground", (-9.0, -0.2, -7.0), (9.0, 0.0, 7.0), (95, 140, 90), extras={"ColliderMarker": 1})
for label, x, z in (("A", -6.0, -4.0), ("B", 0.0, -5.0), ("C", -3.0, 2.0)):
    yard.box(f"Post.{label}", (-0.1, 0.0, -0.1), (0.1, 0.6, 0.1), (230, 200, 80), at=(x, 0.0, z))
yard.node("Guard", (-6.0, 0.0, 0.0), extras={"Kind": "Guard", "Speed": 3.0, "Round": "Post.A, Post.B, Post.C"})
yard.box("Crate.001", (-0.4, 0.0, -0.4), (0.4, 0.8, 0.4), (160, 110, 60), at=(3.0, 0.0, 3.0), extras={"Kind": "Crate"})
yard.box(
    "Crate.002", (-0.4, 0.0, -0.4), (0.4, 0.8, 0.4), (160, 110, 60), at=(4.2, 0.0, 3.2),
    extras={"Kind": "Crate", "Weight": 40.0, "Contents": "coin, key", "Points": 50},
)
lamp_copy(yard, "Lamp.A", (-7.5, 0.0, -6.0), {})
# (A colour arrives as Blender keeps it: three numbers from 0 to 1.)
lamp_copy(yard, "Lamp.B", (7.5, 0.0, -6.0), {"Brightness": 3.5, "Tint": [1.0, 0.5, 0.25]})
yard.box("Lamp.C", (-0.2, 0.0, -0.2), (0.2, 0.5, 0.2), (255, 255, 255), at=(6.0, 0.0, 5.0), extras={"Kind": "Lamp"})
# (An angle is kept in radians; the add-on shows it in degrees.)
yard.box(
    "Door", (0.0, 0.0, -0.06), (1.4, 2.2, 0.06), (120, 80, 50), at=(5.0, 0.0, -6.5),
    extras={"Kind": "Door", "Opens": "Lamp.B", "Open": True, "Swing": math.radians(60.0)},
)
yard.node(
    "Nest", (4.0, 0.0, -1.0),
    extras={"Spawner": "Guard", "SpawnCount": 3, "SpawnEvery": 0.5, "SpawnMaxAlive": 2, "SpawnScatter": 2.0, "Speed": 1.5},
)
yard.node("Start", (0.0, 0.0, 5.0), extras={"SpawnPoint": "start"})
yard.write("levels", "LVL_Yard")

# -- The level with mistakes -------------------------------------------------------------
wrong = File()
wrong.node("Ghost", (0.0, 0.0, 0.0), extras={"Kind": "Gost"})
wrong.node("Lamp.Typo", (1.0, 0.0, 0.0), extras={"Kind": "Lamp", "Brightnes": 3.0})
wrong.node("Lamp.Far", (2.0, 0.0, 0.0), extras={"Kind": "Lamp", "Brightness": 9.0})
wrong.node("Crate.Odd", (3.0, 0.0, 0.0), extras={"Kind": "Crate", "Weight": "heavy"})
wrong.node("Old", (4.0, 0.0, 0.0), extras={"Kind": "Crate", "WalkSpeed": 2.0})
wrong.write("levels", "LVL_Wrong")
