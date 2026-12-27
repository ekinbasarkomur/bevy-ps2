#!/usr/bin/env python3
"""Makes this example's figure: assets/characters/CH_Fencer.glb.

Four objects, as a small rig made in Blender would export them:

    Fencer ─ Body        a box, 1.6 metres tall
           └ Arm         an empty at the shoulder, 1.2 metres up; the animation turns it
               └ Blade   a thin box 1.2 metres long, held out along the arm's −z

One animation, "Slash", turns the arm about the upright axis (0 degrees: the blade
points forwards, along −z; more turns it to the left):

    0.00 s to 0.10 s   held back at −80 degrees (to the right)
    0.10 s to 0.30 s   the cut: to +40 degrees
    0.30 s to 0.50 s   the follow-through: on to +110 degrees
    0.50 s to 0.70 s   held there

and it has two events, written as custom properties of the Arm the way Blender
exports them: `Event.Slash.hit_on` at 0.10 s and `Event.Slash.hit_off` at 0.30 s. The
example's hit area is on between the two.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/hitboxes/make-assets.py`.
"""
import json, math, os, struct

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "characters")
os.makedirs(out, exist_ok=True)

SHOULDER = 1.2
KEYS = [(0.0, -80.0), (0.1, -80.0), (0.3, 40.0), (0.5, 110.0), (0.7, 110.0)]
EVENTS = {"Event.Slash.hit_on": 0.1, "Event.Slash.hit_off": 0.3}


def q_y(degrees):
    """A turn about y: it takes −z towards −x."""
    h = math.radians(degrees) / 2
    return (0.0, math.sin(h), 0.0, math.cos(h))


def box(low, high):
    """A box's 24 corners, their normals and its 12 triangles (anticlockwise from outside)."""
    positions, normals, triangles = [], [], []
    for axis in range(3):
        for sign in (-1, 1):
            u, v = (axis + 1) % 3, (axis + 2) % 3
            normal = [0.0, 0.0, 0.0]
            normal[axis] = float(sign)
            base = len(positions)
            for du, dv in ((0, 0), (1, 0), (1, 1), (0, 1)):
                p = [0.0, 0.0, 0.0]
                p[axis] = high[axis] if sign > 0 else low[axis]
                p[u] = high[u] if du else low[u]
                p[v] = high[v] if dv else low[v]
                positions.append(p)
                normals.append(normal)
            order = (0, 1, 2, 0, 2, 3) if sign > 0 else (0, 2, 1, 0, 3, 2)
            triangles += [base + i for i in order]
    return positions, normals, triangles


def build():
    blob = bytearray()
    views, accessors = [], []

    def push(data, count, kind, component, target=None, extra=None):
        while len(blob) % 4:
            blob.append(0)
        view = {"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)}
        if target:
            view["target"] = target
        views.append(view)
        blob.extend(data)
        accessor = {"bufferView": len(views) - 1, "componentType": component, "count": count, "type": kind}
        accessor.update(extra or {})
        accessors.append(accessor)
        return len(accessors) - 1

    flat = lambda rows: [x for r in rows for x in r]
    meshes = []
    for name, low, high, material in (
        ("Body", (-0.25, 0.0, -0.15), (0.25, 1.6, 0.15), 0),
        ("Blade", (-0.03, -0.03, -0.6), (0.03, 0.03, 0.6), 1),
    ):
        positions, normals, indices = box(low, high)
        a_pos = push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": list(low), "max": list(high)})
        a_nrm = push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962)
        a_idx = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        meshes.append({"name": name, "primitives": [{"attributes": {"POSITION": a_pos, "NORMAL": a_nrm}, "indices": a_idx, "material": material}]})

    times = [t for t, _ in KEYS]
    turns = [q_y(d) for _, d in KEYS]
    a_time = push(struct.pack(f"<{len(times)}f", *times), len(times), "SCALAR", 5126, None, {"min": [times[0]], "max": [times[-1]]})
    a_turn = push(struct.pack(f"<{len(turns) * 4}f", *flat(turns)), len(turns), "VEC4", 5126)

    nodes = [
        {"name": "Fencer", "children": [1, 2]},
        {"name": "Body", "mesh": 0},
        {"name": "Arm", "translation": [0.0, SHOULDER, 0.0], "rotation": list(turns[0]), "children": [3], "extras": EVENTS},
        {"name": "Blade", "mesh": 1, "translation": [0.0, 0.0, -0.75]},
    ]
    doc = {
        "asset": {"version": "2.0", "generator": "examples/hitboxes/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": [0]}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [
            {"name": "Cloth", "pbrMetallicRoughness": {"baseColorFactor": [0.25, 0.4, 0.75, 1.0]}},
            {"name": "Steel", "pbrMetallicRoughness": {"baseColorFactor": [0.85, 0.85, 0.9, 1.0]}},
        ],
        "animations": [{
            "name": "Slash",
            "samplers": [{"input": a_time, "output": a_turn}],
            "channels": [{"sampler": 0, "target": {"node": 2, "path": "rotation"}}],
        }],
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
    path = os.path.join(out, "CH_Fencer.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{path}: {len(nodes)} objects, 24 triangles, 1 animation of {times[-1]} s with {len(EVENTS)} events")


build()
