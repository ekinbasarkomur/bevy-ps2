#!/usr/bin/env python3
"""Makes this example's figure: assets/characters/CH_Walker.glb.

Seven objects, as a small rig made in Blender would export them:

    Walker ─ Body          a box from the hips (0.7 metres up) to 1.6 metres
           ├ LegL          an empty at the left hip; the animation swings it
           │   ├ ShinL     a thin box 0.7 metres long, hanging from the hip
           │   └ FootL     an empty at the sole: where the dust of a step starts
           └ LegR ─ ShinR, FootR   the same on the right

One animation, "Walk", 0.6 seconds long and made to repeat: each leg swings 30 degrees
forwards and back, the two in turn. It has two events, written as custom properties of
LegL the way Blender exports them: `Event.Walk.StepL` at 0.16 s and `Event.Walk.StepR`
at 0.46 s, the moments a foot passes under the body. The example hangs a sound and a
puff of dust on each.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/reactions/make-assets.py`.
"""
import json, math, os, struct

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "characters")
os.makedirs(out, exist_ok=True)

HIP = 0.7
SWING = 30.0
KEYS = [(0.0, 1.0), (0.3, -1.0), (0.6, 1.0)]
EVENTS = {"Event.Walk.StepL": 0.16, "Event.Walk.StepR": 0.46}


def q_x(degrees):
    """A turn about x (the axis from hip to hip): it swings a hanging leg forwards and back."""
    h = math.radians(degrees) / 2
    return (math.sin(h), 0.0, 0.0, math.cos(h))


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
        ("Body", (-0.22, HIP, -0.13), (0.22, 1.6, 0.13), 0),
        ("Shin", (-0.07, -HIP, -0.07), (0.07, 0.0, 0.07), 1),
    ):
        positions, normals, indices = box(low, high)
        a_pos = push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": list(low), "max": list(high)})
        a_nrm = push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962)
        a_idx = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        meshes.append({"name": name, "primitives": [{"attributes": {"POSITION": a_pos, "NORMAL": a_nrm}, "indices": a_idx, "material": material}]})

    times = [t for t, _ in KEYS]
    left = [q_x(SWING * s) for _, s in KEYS]
    right = [q_x(-SWING * s) for _, s in KEYS]
    a_time = push(struct.pack(f"<{len(times)}f", *times), len(times), "SCALAR", 5126, None, {"min": [times[0]], "max": [times[-1]]})
    a_left = push(struct.pack(f"<{len(left) * 4}f", *flat(left)), len(left), "VEC4", 5126)
    a_right = push(struct.pack(f"<{len(right) * 4}f", *flat(right)), len(right), "VEC4", 5126)

    nodes = [
        {"name": "Walker", "children": [1, 2, 5]},
        {"name": "Body", "mesh": 0},
        {"name": "LegL", "translation": [-0.12, HIP, 0.0], "rotation": list(left[0]), "children": [3, 4], "extras": EVENTS},
        {"name": "ShinL", "mesh": 1},
        {"name": "FootL", "translation": [0.0, -HIP, 0.0]},
        {"name": "LegR", "translation": [0.12, HIP, 0.0], "rotation": list(right[0]), "children": [6, 7]},
        {"name": "ShinR", "mesh": 1},
        {"name": "FootR", "translation": [0.0, -HIP, 0.0]},
    ]
    doc = {
        "asset": {"version": "2.0", "generator": "examples/reactions/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": [0]}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [
            {"name": "Coat", "pbrMetallicRoughness": {"baseColorFactor": [0.75, 0.45, 0.2, 1.0]}},
            {"name": "Cloth", "pbrMetallicRoughness": {"baseColorFactor": [0.25, 0.3, 0.45, 1.0]}},
        ],
        "animations": [{
            "name": "Walk",
            "samplers": [{"input": a_time, "output": a_left}, {"input": a_time, "output": a_right}],
            "channels": [
                {"sampler": 0, "target": {"node": 2, "path": "rotation"}},
                {"sampler": 1, "target": {"node": 5, "path": "rotation"}},
            ],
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
    path = os.path.join(out, "CH_Walker.glb")
    with open(path, "wb") as f:
        f.write(glb)
    print(f"{os.path.relpath(path, here)}: {len(nodes)} objects, 36 triangles, 1 animation of {times[-1]} s with {len(EVENTS)} events")


build()
