#!/usr/bin/env python3
"""Makes this example's models: assets/levels/LVL_Street.glb and assets/characters/CH_Reed.glb.

The level, as Blender would export it, with custom properties on its objects (glTF
"extras", which is where Blender's exporter writes them):

    Ground        (nothing)                 260 m by 160 m of ground
    Block.N1-N6   Occluder = 1              six tall blocks along the north side of a
    Block.S1-S6   Occluder = 1              street and six along the south side, 22 m
                                            wide with alleys of 8 m between them. Each
                                            is a box, sunk 2 m into the ground
    Block.N5      Occluder = 1,             the fifth on the north side has a roof that
                  OccluderMargin = 2        sticks out 2 m all round: the box of its mesh
                                            is larger than its body, and the margin
                                            takes that off again
    Arch          (nothing)                 two pillars and a beam across the east end
                                            of the street. One can see through it, so
                                            it is no occluder
    Silo          DrawDistance = 60         an eight-sided tower beyond the arch, 24 m
                                            across: not a box
    Silo.Core     Occluder = 1,             a plain box modelled inside the silo, 15 m
                  OccluderOnly = 1,         square. It gives the silo's occluder and is
                  DrawDistance = 60         never drawn. It has the silo's own draw
                                            distance, so that it stops hiding when the
                                            silo is not drawn

`Occluder`, `OccluderMargin` and `OccluderOnly` are for the game, which registers
`Occluder` as the component of the same name, and `DrawDistance` as `DrawWithin`.

The character is a reed of two boxes on two bones, with one animation, "Sway".

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/occluders/make-assets.py`.
The numbers below are also in `src/lib.rs`, which checks what it draws against them.
"""
import json, math, os, struct

here = os.path.dirname(os.path.abspath(__file__))

# The blocks: where each one's middle is along the street, and how high each is.
BLOCK_X = (-75.0, -45.0, -15.0, 15.0, 45.0, 75.0)
HEIGHTS = {"N": (22.0, 30.0, 18.0, 26.0, 18.0, 24.0), "S": (28.0, 18.0, 24.0, 20.0, 30.0, 22.0)}
# Half a block's width along the street and half its depth; how far its middle is from
# the middle of the street; how deep it goes into the ground.
HALF_WIDE, HALF_DEEP, ROW_Z, SUNK = 11.0, 10.0, 18.0, 2.0
# The roof of the block with eaves: how far it sticks out, and how thick it is.
EAVES, ROOF = 2.0, 1.0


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


def together(*shapes):
    """Several shapes as one mesh."""
    positions, normals, triangles = [], [], []
    for shape in shapes:
        base = len(positions)
        positions += shape[0]
        normals += shape[1]
        triangles += [tuple(i + base for i in triangle) for triangle in shape[2]]
    return positions, normals, triangles


def ground():
    """The ground: squares of 20 m, each two triangles, in two greys."""
    positions, normals, colours, triangles = [], [], [], []
    for row in range(8):
        for column in range(13):
            x, z = column * 20.0 - 130.0, row * 20.0 - 80.0
            street = row in (3, 4)
            dark = (row + column) % 2 == 0
            shade = (0.34 if dark else 0.38) if street else (0.30 if dark else 0.36)
            colour = (shade, shade, shade * 1.05, 1.0) if street else (shade * 0.9, shade * 1.25, shade * 0.8, 1.0)
            base = len(positions)
            positions += [(x, 0.0, z), (x, 0.0, z + 20.0), (x + 20.0, 0.0, z + 20.0), (x + 20.0, 0.0, z)]
            normals += [(0.0, 1.0, 0.0)] * 4
            colours += [colour] * 4
            triangles += [(base, base + 1, base + 2), (base, base + 2, base + 3)]
    return positions, normals, triangles, colours


def prism(sides, radius, low, high):
    """An upright prism with `sides` flat sides, one of them facing +x."""
    positions, normals, triangles = [], [], []
    ring = [
        (radius * math.cos((n + 0.5) * math.tau / sides), radius * math.sin((n + 0.5) * math.tau / sides))
        for n in range(sides)
    ]
    for n in range(sides):
        (x0, z0), (x1, z1) = ring[n], ring[(n + 1) % sides]
        middle = (n + 1) * math.tau / sides
        normal = (math.cos(middle), 0.0, math.sin(middle))
        base = len(positions)
        positions += [(x0, low, z0), (x0, high, z0), (x1, high, z1), (x1, low, z1)]
        normals += [normal] * 4
        triangles += [(base, base + 1, base + 2), (base, base + 2, base + 3)]
    # The top, as a fan.
    base = len(positions)
    positions += [(0.0, high, 0.0)] + [(x, high, z) for x, z in ring]
    normals += [(0.0, 1.0, 0.0)] * (sides + 1)
    triangles += [(base, base + 1 + (n + 1) % sides, base + 1 + n) for n in range(sides)]
    return positions, normals, triangles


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
        doc["asset"] = {"version": "2.0", "generator": "examples/occluders/make-assets.py"}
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
    meshes, nodes = [], []

    def add(name, shape, material, at, extras=None):
        meshes.append(glb.mesh(name, shape, material))
        node = {"name": name, "mesh": len(meshes) - 1, "translation": list(at)}
        if extras:
            node["extras"] = extras
        nodes.append(node)

    add("Ground", ground(), 0, (0.0, 0.0, 0.0))
    for side, sign in (("N", 1.0), ("S", -1.0)):
        for number, (x, height) in enumerate(zip(BLOCK_X, HEIGHTS[side]), 1):
            name = f"Block.{side}{number}"
            body = box((-HALF_WIDE, -SUNK, -HALF_DEEP), (HALF_WIDE, height, HALF_DEEP))
            extras = {"Occluder": 1}
            if name == "Block.N5":
                roof = box(
                    (-HALF_WIDE - EAVES, height, -HALF_DEEP - EAVES),
                    (HALF_WIDE + EAVES, height + ROOF, HALF_DEEP + EAVES),
                )
                body = together(body, roof)
                extras["OccluderMargin"] = EAVES
            add(name, body, 1 + (number + (side == "S")) % 2, (x, 0.0, sign * ROW_Z), extras)
    # The arch across the street's east end: pillars 3 m thick, 10 m high, a beam on top.
    arch = together(
        box((-2.0, -SUNK, -8.0), (2.0, 10.0, -5.0)),
        box((-2.0, -SUNK, 5.0), (2.0, 10.0, 8.0)),
        box((-2.0, 10.0, -8.0), (2.0, 13.0, 8.0)),
    )
    add("Arch", arch, 3, (100.0, 0.0, 0.0))
    # The silo beyond it, and the box inside it that is its occluder.
    # (Both are drawn, and used, from the same distance: a box that stands for something
    # must stop hiding when that thing is no longer drawn.)
    add("Silo", prism(8, 12.0, -SUNK, 24.0), 4, (130.0, 0.0, 0.0), {"DrawDistance": 60})
    core = {"Occluder": 1, "OccluderOnly": 1, "DrawDistance": 60}
    add("Silo.Core", box((-7.5, -SUNK, -7.5), (7.5, 23.5, 7.5)), 4, (130.0, 0.0, 0.0), core)
    materials = [
        ("Ground", [1.0, 1.0, 1.0, 1.0]),
        ("Brick", [0.62, 0.42, 0.34, 1.0]),
        ("Plaster", [0.72, 0.68, 0.58, 1.0]),
        ("Stone", [0.55, 0.55, 0.6, 1.0]),
        ("Tin", [0.5, 0.62, 0.66, 1.0]),
    ]
    glb.write(
        os.path.join(here, "assets", "levels", "LVL_Street.glb"),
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
    shape = together(lower, upper)
    joints = [0] * len(lower[0]) + [1] * len(upper[0])
    mesh = glb.mesh("Reed", shape, 0, joints)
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
