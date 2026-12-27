#!/usr/bin/env python3
"""Makes this example's models: assets/levels/LVL_Plain.glb and assets/characters/CH_Reed.glb.

The level, as Blender would export it, with custom properties on its objects (glTF
"extras", which is where Blender's exporter writes them):

    Ground0    DrawCell = 0      a flat ground of 512 m by 512 m, 8,192 triangles, left
                                 as one mesh: drawn whole or not at all
    Ground64   DrawCell = 64     the same ground, cut by the converter into 64 pieces
    Ground32   (nothing)         the same, cut into 256 pieces of 32 m: what
                                 assets/lod.toml says for this file
    Ground16   DrawCell = 16     the same, cut into 1,024 pieces
    Tower      DrawDistance = 400, DrawRadius = 20     a landmark: drawn from far away
    Pebble1-4  DrawDistance = 15                       clutter: drawn only up close
    Beacon     DrawDistance = 0                        always drawn

`DrawCell` is for the converter (the pieces); `DrawDistance` and `DrawRadius` are for
the game, which registers them as the component `DrawWithin`. The four grounds lie in
the same place; the example shows one at a time.

The character is a reed of two boxes on two bones, with one animation, "Sway".

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/draw-distance/make-assets.py`.
"""
import json, math, os, struct

here = os.path.dirname(os.path.abspath(__file__))

# The ground: SIDE metres each way, in squares of STEP metres, centred on the origin.
SIDE, STEP = 512.0, 8.0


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


def ground():
    """The ground: a grid of squares, each two triangles, painted in patches of 32 m."""
    count = int(SIDE / STEP)
    positions, normals, colours, triangles = [], [], [], []
    for row in range(count + 1):
        for column in range(count + 1):
            x, z = column * STEP - SIDE / 2, row * STEP - SIDE / 2
            positions.append((x, 0.0, z))
            normals.append((0.0, 1.0, 0.0))
            dark = (math.floor(x / 32.0) + math.floor(z / 32.0)) % 2 == 0
            colours.append((0.20, 0.42, 0.18, 1.0) if dark else (0.30, 0.55, 0.24, 1.0))
    for row in range(count):
        for column in range(count):
            a = row * (count + 1) + column
            b, c, d = a + 1, a + count + 1, a + count + 2
            triangles += [(a, c, b), (b, c, d)]
    return positions, normals, triangles, colours


class Glb:
    def __init__(self):
        self.blob, self.views, self.accessors = bytearray(), [], []

    def push(self, data, count, kind, component, target=None, extra=None):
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

    def floats(self, rows, kind, target=34962, extra=None):
        flat = [x for row in rows for x in row]
        return self.push(struct.pack(f"<{len(flat)}f", *flat), len(rows), kind, 5126, target, extra)

    def mesh(self, name, shape, material, joints=None):
        positions, normals, triangles = shape[:3]
        lo = [min(p[i] for p in positions) for i in range(3)]
        hi = [max(p[i] for p in positions) for i in range(3)]
        attributes = {
            "POSITION": self.floats(positions, "VEC3", extra={"min": lo, "max": hi}),
            "NORMAL": self.floats(normals, "VEC3"),
        }
        if len(shape) > 3:
            attributes["COLOR_0"] = self.floats(shape[3], "VEC4")
        if joints:
            rows = [(joint, 0, 0, 0) for joint in joints]
            flat = [x for row in rows for x in row]
            attributes["JOINTS_0"] = self.push(struct.pack(f"<{len(flat)}B", *flat), len(rows), "VEC4", 5121, 34962)
            attributes["WEIGHTS_0"] = self.floats([(1.0, 0.0, 0.0, 0.0)] * len(rows), "VEC4")
        indices = [i for triangle in triangles for i in triangle]
        index = self.push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        return {"name": name, "primitives": [{"attributes": attributes, "indices": index, "material": material}]}

    def write(self, path, doc):
        doc = dict(doc, buffers=[{"byteLength": len(self.blob)}], bufferViews=self.views, accessors=self.accessors)
        doc["asset"] = {"version": "2.0", "generator": "examples/draw-distance/make-assets.py"}
        text = json.dumps(doc, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        while len(self.blob) % 4:
            self.blob.append(0)
        glb = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(self.blob))
        glb += struct.pack("<I4s", len(text), b"JSON") + text
        glb += struct.pack("<I4s", len(self.blob), b"BIN\0") + bytes(self.blob)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(glb)
        print(f"{os.path.relpath(path, here)}: {len(doc['nodes'])} objects, {len(glb)} bytes")


def level():
    glb = Glb()
    field = ground()
    meshes, nodes = [], []
    # Four grounds in the same place, each with a mesh of its own (the converter cuts
    # a mesh, not an object).
    for name, cell in (("Ground0", 0), ("Ground64", 64), ("Ground32", None), ("Ground16", 16)):
        meshes.append(glb.mesh(name, field, 0))
        node = {"name": name, "mesh": len(meshes) - 1}
        if cell is not None:
            node["extras"] = {"DrawCell": cell}
        nodes.append(node)
    meshes.append(glb.mesh("Tower", box((-3.0, 0.0, -3.0), (3.0, 40.0, 3.0)), 1))
    nodes.append({"name": "Tower", "mesh": len(meshes) - 1, "translation": [0.0, 0.0, -100.0], "extras": {"DrawDistance": 400, "DrawRadius": 20}})
    meshes.append(glb.mesh("Pebble", box((-0.3, 0.0, -0.3), (0.3, 0.4, 0.3)), 2))
    for number, x in enumerate((-150.0, -50.0, 50.0, 150.0), 1):
        nodes.append({"name": f"Pebble{number}", "mesh": len(meshes) - 1, "translation": [x, 0.0, 10.0], "extras": {"DrawDistance": 15}})
    meshes.append(glb.mesh("Beacon", box((-1.0, 0.0, -1.0), (1.0, 12.0, 1.0)), 3))
    nodes.append({"name": "Beacon", "mesh": len(meshes) - 1, "translation": [-250.0, 0.0, 60.0], "extras": {"DrawDistance": 0}})
    materials = [
        ("Ground", [1.0, 1.0, 1.0, 1.0]),
        ("Stone", [0.62, 0.6, 0.56, 1.0]),
        ("Pebble", [0.4, 0.3, 0.22, 1.0]),
        ("Beacon", [0.95, 0.5, 0.1, 1.0]),
    ]
    glb.write(
        os.path.join(here, "assets", "levels", "LVL_Plain.glb"),
        {
            "scene": 0,
            "scenes": [{"name": "Scene", "nodes": list(range(len(nodes)))}],
            "nodes": nodes,
            "meshes": meshes,
            "materials": [{"name": n, "pbrMetallicRoughness": {"baseColorFactor": c}} for n, c in materials],
        },
    )


def reed():
    glb = Glb()
    lower = box((-0.15, 0.0, -0.15), (0.15, 1.0, 0.15))
    upper = box((-0.1, 1.0, -0.1), (0.1, 2.0, 0.1))
    positions = lower[0] + upper[0]
    normals = lower[1] + upper[1]
    triangles = lower[2] + [tuple(i + len(lower[0]) for i in t) for t in upper[2]]
    joints = [0] * len(lower[0]) + [1] * len(upper[0])
    mesh = glb.mesh("Reed", (positions, normals, triangles), 0, joints)
    # Each bone's matrix from the mesh's rest pose into the bone's own space, column
    # by column: the root is at the origin, the tip one metre up.
    one = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]
    rest = glb.push(struct.pack("<32f", *one, 0.0, 0.0, 0.0, 1.0, *one, 0.0, -1.0, 0.0, 1.0), 2, "MAT4", 5126)
    # "Sway": the tip leans one way and the other about z, once in two seconds.
    times = [0.0, 0.5, 1.0, 1.5, 2.0]
    turns = [(0.0, 0.0, math.sin(a / 2), math.cos(a / 2)) for a in (0.0, 0.5, 0.0, -0.5, 0.0)]
    a_time = glb.floats([(t,) for t in times], "SCALAR", None, {"min": [0.0], "max": [2.0]})
    a_turn = glb.floats(turns, "VEC4", None)
    nodes = [
        {"name": "Root", "children": [1]},
        {"name": "Tip", "translation": [0.0, 1.0, 0.0]},
        {"name": "Reed_body", "mesh": 0, "skin": 0},
    ]
    glb.write(
        os.path.join(here, "assets", "characters", "CH_Reed.glb"),
        {
            "scene": 0,
            "scenes": [{"name": "Scene", "nodes": [0, 2]}],
            "nodes": nodes,
            "meshes": [mesh],
            "materials": [{"name": "Reed", "pbrMetallicRoughness": {"baseColorFactor": [0.75, 0.7, 0.3, 1.0]}}],
            "skins": [{"name": "Armature", "joints": [0, 1], "inverseBindMatrices": rest}],
            "animations": [
                {
                    "name": "Sway",
                    "samplers": [{"input": a_time, "output": a_turn, "interpolation": "LINEAR"}],
                    "channels": [{"sampler": 0, "target": {"node": 1, "path": "rotation"}}],
                }
            ],
        },
    )


level()
reed()
