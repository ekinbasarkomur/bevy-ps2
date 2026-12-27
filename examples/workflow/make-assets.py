#!/usr/bin/env python3
"""Makes this example's assets: a yard, a second level with mistakes in it, and two props.

Everything is written as Blender's glTF export writes it, custom properties included, and
with the properties laid out as the Blender add-on (tools/blender/bevy_ps2_props) leaves
them, so that the repository needs no modelling program to reproduce them:

  assets/props/PROP_Lamp.glb    a post and a head under an empty `Lamp`, the prop's
                                root, with `Kind` = "Lamp" and `Brightness` = 2: the
                                value of every copy that does not say otherwise.
  assets/characters/CH_Guard.glb  the figure a guard looks like (its kind loads it):
                                one mesh on three bones (hips and two legs), with the
                                animations "Walk" and "Idle".
  assets/levels/LVL_Yard.glb    a floor to walk on, three posts, and:
      Guard      `Kind` = "Guard", `Speed` = 3, `Round` = the three posts' names
      Crate.001  `Kind` = "Crate" and nothing else: every default
      Crate.002  `Kind` = "Crate", `Weight` = 40, `Contents` = "coin, key", `Points` = 50,
                 `Spill` = three numbers (a vector), `Lid` = the name of the mesh
                 object on top of it
      Lamp.A     a collection instance of PROP_Lamp, as Blender exports one: an empty
                 with `PropSpawn` = "Lamp" and a copy of the prop's objects under it
                 (which the converter leaves out). Changes nothing.
      Lamp.B     the same, with `Brightness` = 3.5 and a `Tint`: this copy's own values
      Lamp.C     a box in the level itself with `Kind` = "Lamp": the kind's defaults,
                 and `Glow` = four numbers (a colour with how see-through it is)
      Post.A     `LookFor` = "Door" and `Range` = 12: the engine's `LineOfSight`, looking
                 for one object by its name
      Door       `Kind` = "Door", `Opens` = "Lamp.B" (another object), `Open` = on,
                 `Leads` = "Wrong" (the name of a level)
      Nest       `Spawner` = "Guard" with its count, pace and limit, and `Speed` = 1.5
                 and `Facing` = three numbers (a direction) for the guards it makes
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
        return self.boxes_mesh(label, [(low, high, 0)], color, bones=False)

    def boxes_mesh(self, label, boxes, color, bones=True):
        """One mesh of several boxes, each (low, high, the bone it follows)."""
        positions, normals, indices, joints = [], [], [], []
        for low, high, bone in boxes:
            for normal, corners in SIDES:
                first = len(positions)
                for pick in corners:
                    positions.append(tuple(high[i] if pick[i] else low[i] for i in range(3)))
                    normals.append(normal)
                    joints.append((bone, 0, 0, 0))
                indices += [first, first + 1, first + 2, first, first + 2, first + 3]
        flat = lambda rows: [x for row in rows for x in row]
        low = [min(p[i] for p in positions) for i in range(3)]
        high = [max(p[i] for p in positions) for i in range(3)]
        attributes = {
            "POSITION": self.push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": list(low), "max": list(high)}),
            "NORMAL": self.push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962),
        }
        if bones:
            # Every corner follows one bone wholly.
            attributes["JOINTS_0"] = self.push(struct.pack(f"<{len(joints) * 4}B", *flat(joints)), len(joints), "VEC4", 5121, 34962)
            attributes["WEIGHTS_0"] = self.push(struct.pack(f"<{len(joints) * 4}f", *([1.0, 0.0, 0.0, 0.0] * len(joints))), len(joints), "VEC4", 5126, 34962)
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

    def write(self, folder, name, **more):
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
        doc.update(more)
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

# The guards' figure, as Blender exports a mesh with an armature: the bones are objects
# (the hips, and under them the two legs), and the mesh object names them as its skin.
guard = File()
HIP = 0.7
hips = guard.node("Hips", (0.0, HIP, 0.0))
guard.node("Leg.L", (-0.15, 0.0, 0.0), parent=hips)
guard.node("Leg.R", (0.15, 0.0, 0.0), parent=hips)
figure = guard.boxes_mesh(
    "Guard",
    [
        ((-0.3, HIP, -0.2), (0.3, 1.4, 0.2), 0),        # the body
        ((-0.2, 1.4, -0.2), (0.2, 1.8, 0.2), 0),        # the head
        ((-0.05, 1.55, -0.32), (0.05, 1.65, -0.2), 0),  # the nose: it looks along -z
        ((-0.25, 0.0, -0.1), (-0.05, HIP, 0.1), 1),     # the left leg
        ((0.05, 0.0, -0.1), (0.25, HIP, 0.1), 2),       # the right leg
    ],
    (200, 70, 60),
)
body = guard.node("Guard", mesh=figure)
guard.nodes[body]["skin"] = 0
# Each bone's matrix from the mesh's rest pose into the bone's own space, column by
# column: the bone's place, taken off.
rest = []
for x in (0.0, -0.15, 0.15):
    rest += [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -x, -HIP, 0.0, 1.0]


def track(times, turns):
    """An animation's times and the turns at them, as accessors."""
    last = guard.push(struct.pack(f"<{len(times)}f", *times), len(times), "SCALAR", 5126, None, {"min": [times[0]], "max": [times[-1]]})
    flat = [x for turn in turns for x in turn]
    return last, guard.push(struct.pack(f"<{len(flat)}f", *flat), len(turns), "VEC4", 5126, None)


about_x = lambda angle: (math.sin(angle / 2), 0.0, 0.0, math.cos(angle / 2))
about_y = lambda angle: (0.0, math.sin(angle / 2), 0.0, math.cos(angle / 2))
STEP = [0.0, 0.25, 0.5, 0.75, 1.0]
left = track(STEP, [about_x(a) for a in (0.0, 0.6, 0.0, -0.6, 0.0)])
right = track(STEP, [about_x(a) for a in (0.0, -0.6, 0.0, 0.6, 0.0)])
look = track([0.0, 0.5, 1.0, 1.5, 2.0], [about_y(a) for a in (0.0, 0.25, 0.0, -0.25, 0.0)])
turn = lambda sampler, bone: {"sampler": sampler, "target": {"node": bone, "path": "rotation"}}
guard.write(
    "characters", "CH_Guard",
    skins=[{"name": "Armature", "joints": [0, 1, 2], "inverseBindMatrices": guard.push(struct.pack("<48f", *rest), 3, "MAT4", 5126, None)}],
    animations=[
        # Walking: the legs swing against each other, a step a second.
        {
            "name": "Walk",
            "samplers": [{"input": left[0], "output": left[1], "interpolation": "LINEAR"}, {"input": right[0], "output": right[1], "interpolation": "LINEAR"}],
            "channels": [turn(0, 1), turn(1, 2)],
        },
        # Standing: it looks one way and the other, once in two seconds.
        {"name": "Idle", "samplers": [{"input": look[0], "output": look[1], "interpolation": "LINEAR"}], "channels": [turn(0, 0)]},
    ],
)

# -- The yard ----------------------------------------------------------------------------
yard = File()
yard.box("Floor", (-9.0, -0.2, -7.0), (9.0, 0.0, 7.0), (95, 140, 90))
yard.box("Ground", (-9.0, -0.2, -7.0), (9.0, 0.0, 7.0), (95, 140, 90), extras={"ColliderMarker": 1})
for label, x, z in (("A", -6.0, -4.0), ("B", 0.0, -5.0), ("C", -3.0, 2.0)):
    # (The first post watches the door: a property that names another object, made a
    # component by a rule of the engine's that waits for the whole scene.)
    watch = {"LookFor": "Door", "Range": 12.0} if label == "A" else None
    yard.box(f"Post.{label}", (-0.1, 0.0, -0.1), (0.1, 0.6, 0.1), (230, 200, 80), at=(x, 0.0, z), extras=watch)
yard.node("Guard", (-6.0, 0.0, 0.0), extras={"Kind": "Guard", "Speed": 3.0, "Round": "Post.A, Post.B, Post.C"})
yard.box("Crate.001", (-0.4, 0.0, -0.4), (0.4, 0.8, 0.4), (160, 110, 60), at=(3.0, 0.0, 3.0), extras={"Kind": "Crate"})
# (A vector is three numbers in Blender's axes, z up: half a metre along x and one up.
# A mesh is named like any object.)
full = yard.box(
    "Crate.002", (-0.4, 0.0, -0.4), (0.4, 0.8, 0.4), (160, 110, 60), at=(4.2, 0.0, 3.2),
    extras={"Kind": "Crate", "Weight": 40.0, "Contents": "coin, key", "Points": 50, "Spill": [0.5, 0.0, 1.0], "Lid": "Crate.002.Lid"},
)
yard.box("Crate.002.Lid", (-0.44, 0.8, -0.44), (0.44, 0.88, 0.44), (120, 80, 40), parent=full)
lamp_copy(yard, "Lamp.A", (-7.5, 0.0, -6.0), {})
# (A colour arrives as Blender keeps it: three numbers from 0 to 1.)
lamp_copy(yard, "Lamp.B", (7.5, 0.0, -6.0), {"Brightness": 3.5, "Tint": [1.0, 0.5, 0.25]})
# (A colour with how see-through it is: four numbers from 0 to 1.)
yard.box("Lamp.C", (-0.2, 0.0, -0.2), (0.2, 0.5, 0.2), (255, 255, 255), at=(6.0, 0.0, 5.0), extras={"Kind": "Lamp", "Glow": [0.2, 0.6, 1.0, 0.2]})
# (An angle is kept in radians; the add-on shows it in degrees.)
yard.box(
    "Door", (0.0, 0.0, -0.06), (1.4, 2.2, 0.06), (120, 80, 50), at=(5.0, 0.0, -6.5),
    extras={"Kind": "Door", "Opens": "Lamp.B", "Open": True, "Swing": math.radians(60.0), "Leads": "Wrong"},
)
yard.node(
    "Nest", (4.0, 0.0, -1.0),
    extras={"Spawner": "Guard", "SpawnCount": 3, "SpawnEvery": 0.5, "SpawnMaxAlive": 2, "SpawnScatter": 2.0, "Speed": 1.5, "Facing": [1.0, 0.0, 0.0]},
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
