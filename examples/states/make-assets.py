#!/usr/bin/env python3
"""Makes this example's character: assets/characters/CH_States.glb.

The figure of examples/climb and examples/layers (boxes on fourteen bones, Root
included; arms without hand bones):

    Root ─ Hips ─ Torso ─ Head
                │       ├ UpperArm.L ─ LowerArm.L
                │       └ UpperArm.R ─ LowerArm.R
                ├ Thigh.L ─ Shin.L ─ Foot.L
                └ Thigh.R ─ Shin.R ─ Foot.R

with five animations, one for each state of the example's two state machines:

- "Idle" (2 s): standing; the torso sways a little and the arms hang, moving a degree
  or two;
- "Walk" (1.2 s): the legs stride on the spot, the arms swing against them, the torso
  turns a little with each step;
- "Run" (0.8 s): a longer stride with the knees bent further, the arms bent and
  pumping, the torso leaning forwards;
- "Jump" (0.4 s, made to be played once): the knees come up, the arms go up, and it
  ends held in the air;
- "Aim" (2 s): both arms held out forwards, the torso leaning in a little, the head
  still, a small sway; the legs stand. Made for a layer on the upper body (a mask from
  "Torso"), over whatever the legs do.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/states/make-assets.py`.
"""
import json, math, os, struct

here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "assets", "characters")
os.makedirs(out, exist_ok=True)

# Lengths in metres.
THIGH, SHIN = 0.42, 0.40
HIP_SPREAD = 0.12  # each hip joint from the middle, sideways
HIP_BELOW = 0.04  # the hip joints below the Hips bone's head
ANKLE = 0.08  # the ankle above the sole
REST_THIGH, REST_SHIN = 170.0, 20.0  # rest turns about x, in degrees (see below)
UPPER_ARM, FOREARM = 0.33, 0.41
HAND = 0.36  # the middle of the hand, along the forearm from the elbow
SHOULDER_SPREAD, SHOULDER_UP = 0.21, 0.47  # the shoulders in the torso's space
REST_ARM, REST_ELBOW = 180.0, -10.0  # down; the forearm a little forwards


# -- small vector and quaternion helpers (x, y, z) and (x, y, z, w) --------------------
def q_x(degrees):
    """A turn about x: it takes the bone's y axis to (0, cos, sin)."""
    h = math.radians(degrees) / 2
    return (math.sin(h), 0.0, 0.0, math.cos(h))


def q_mul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    )


def q_rotate(q, v):
    x, y, z, w = q
    p = q_mul(q_mul(q, (v[0], v[1], v[2], 0.0)), (-x, -y, -z, w))
    return p[:3]


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


# -- the armature --------------------------------------------------------------------
# (name, parent, translation in the parent's space, rotation)
def armature():
    # Height of the Hips so that the soles touch y = 0 at rest.
    thigh_down = THIGH * math.cos(math.radians(REST_THIGH))
    shin_down = SHIN * math.cos(math.radians(REST_THIGH + REST_SHIN))
    hips_y = ANKLE + HIP_BELOW - thigh_down - shin_down
    bones = [
        ("Root", None, (0, 0, 0), (0, 0, 0, 1)),
        ("Hips", "Root", (0, hips_y, 0), (0, 0, 0, 1)),
        ("Torso", "Hips", (0, 0.05, 0), (0, 0, 0, 1)),
        ("Head", "Torso", (0, 0.55, 0), (0, 0, 0, 1)),
    ]
    for side, x in (("L", SHOULDER_SPREAD), ("R", -SHOULDER_SPREAD)):
        bones += [
            (f"UpperArm.{side}", "Torso", (x, SHOULDER_UP, 0), q_x(REST_ARM)),
            (f"LowerArm.{side}", f"UpperArm.{side}", (0, UPPER_ARM, 0), q_x(REST_ELBOW)),
        ]
    for side, x in (("L", HIP_SPREAD), ("R", -HIP_SPREAD)):
        bones += [
            (f"Thigh.{side}", "Hips", (x, -HIP_BELOW, 0), q_x(REST_THIGH)),
            (f"Shin.{side}", f"Thigh.{side}", (0, THIGH, 0), q_x(REST_SHIN)),
            # The foot bone points forwards (+z): 90° in the world.
            (f"Foot.{side}", f"Shin.{side}", (0, SHIN, 0), q_x(90 - REST_THIGH - REST_SHIN)),
        ]
    return bones


def world_places(bones):
    """Each bone's place in the world at rest: (position, rotation)."""
    places = {}
    for name, parent, t, r in bones:
        if parent is None:
            places[name] = (t, r)
        else:
            pp, pr = places[parent]
            places[name] = (add(pp, q_rotate(pr, t)), q_mul(pr, r))
    return places


def matrix(position, rotation):
    """Column-major 4x4 of a place (no scale)."""
    x, y, z, w = rotation
    m = [
        1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w), 0,
        2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w), 0,
        2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y), 0,
        position[0], position[1], position[2], 1,
    ]
    return m


def inverse_place(position, rotation):
    x, y, z, w = rotation
    back = (-x, -y, -z, w)
    p = q_rotate(back, position)
    return matrix((-p[0], -p[1], -p[2]), back)


# -- the boxes -----------------------------------------------------------------------
# (bone, low corner, high corner) in the bone's own space: y along the bone.
def boxes():
    out = [
        ("Hips", (-0.17, -0.10, -0.09), (0.17, 0.05, 0.09)),
        ("Torso", (-0.16, 0.0, -0.09), (0.16, 0.50, 0.09)),
        ("Head", (-0.10, 0.02, -0.10), (0.10, 0.22, 0.10)),
    ]
    for side in ("L", "R"):
        out += [
            (f"UpperArm.{side}", (-0.045, 0.0, -0.045), (0.045, UPPER_ARM, 0.045)),
            (f"LowerArm.{side}", (-0.04, 0.0, -0.04), (0.04, HAND - 0.05, 0.04)),
            # The hand: a little wider than the forearm.
            (f"LowerArm.{side}", (-0.05, HAND - 0.05, -0.03), (0.05, FOREARM, 0.03)),
        ]
    for side in ("L", "R"):
        out += [
            (f"Thigh.{side}", (-0.06, 0.0, -0.06), (0.06, THIGH, 0.06)),
            (f"Shin.{side}", (-0.05, 0.0, -0.05), (0.05, SHIN, 0.05)),
            # The foot's y runs forwards, its z points down (−z up): heel 6 cm behind the
            # ankle, toes 16 cm in front, sole `ANKLE` below.
            (f"Foot.{side}", (-0.05, -0.06, -0.02), (0.05, 0.16, ANKLE)),
        ]
    return out


def box_corners(low, high):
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


def build():
    bones = armature()
    names = [b[0] for b in bones]
    places = world_places(bones)
    positions, normals, joints, indices = [], [], [], []
    for bone, low, high in boxes():
        p, n, t = box_corners(low, high)
        bp, br = places[bone]
        base = len(positions)
        positions += [add(bp, q_rotate(br, v)) for v in p]
        normals += [q_rotate(br, v) for v in n]
        joints += [names.index(bone)] * len(p)
        indices += [i + base for tri in t for i in tri]

    # Animations: (name, times, {bone: [rotation at each time]}).
    rest = {b[0]: b[3] for b in bones}

    def turned(bone, degrees):
        """The bone's rest turn with `degrees` more about its parent's x."""
        return q_mul(q_x(degrees), rest[bone])

    def q_y(degrees):
        h = math.radians(degrees) / 2
        return (0.0, math.sin(h), 0.0, math.cos(h))

    walk_t = [0.0, 0.3, 0.6, 0.9, 1.2]
    swing = [0.0, 1.0, 0.0, -1.0, 0.0]  # the left leg forwards, back, ...
    walk = {}
    for side, sign in (("L", 1), ("R", -1)):
        walk[f"Thigh.{side}"] = [turned(f"Thigh.{side}", -30 * sign * s_) for s_ in swing]
        walk[f"Shin.{side}"] = [turned(f"Shin.{side}", 25 * max(0.0, -sign * s_) + 5) for s_ in swing]
        # The arm swings against the leg on its side.
        walk[f"UpperArm.{side}"] = [turned(f"UpperArm.{side}", -25 * sign * s_) for s_ in swing]
        walk[f"LowerArm.{side}"] = [turned(f"LowerArm.{side}", -15) for _ in swing]
    walk["Torso"] = [q_y(8 * s_) for s_ in swing]

    aim_t = [0.0, 1.0, 2.0]
    sway = [0.0, 1.0, 0.0]
    aim = {
        # Out forwards (a turn of 90 degrees about x takes the arm's y axis to +z),
        # rising and falling a degree or two.
        "UpperArm.L": [q_mul(q_y(-12), q_x(88 + 2 * w)) for w in sway],
        "UpperArm.R": [q_mul(q_y(12), q_x(90 + 2 * w)) for w in sway],
        "LowerArm.L": [q_x(-20) for _ in sway],
        "LowerArm.R": [q_x(-5) for _ in sway],
        "Torso": [q_x(8 + 1 * w) for w in sway],
        "Head": [q_x(-6) for _ in sway],
    }
    for side in ("L", "R"):
        for bone in (f"Thigh.{side}", f"Shin.{side}"):
            aim[bone] = [rest[bone] for _ in sway]

    idle_t = [0.0, 1.0, 2.0]
    idle = {
        "Torso": [q_y(3 * w) for w in sway],
        "Head": [q_y(-3 * w) for w in sway],
    }
    for side in ("L", "R"):
        idle[f"UpperArm.{side}"] = [turned(f"UpperArm.{side}", 2 * w) for w in sway]

    run_t = [0.0, 0.2, 0.4, 0.6, 0.8]
    run = {}
    for side, sign in (("L", 1), ("R", -1)):
        run[f"Thigh.{side}"] = [turned(f"Thigh.{side}", -50 * sign * s_ - 10) for s_ in swing]
        run[f"Shin.{side}"] = [turned(f"Shin.{side}", 60 * max(0.0, -sign * s_) + 15) for s_ in swing]
        run[f"UpperArm.{side}"] = [turned(f"UpperArm.{side}", -45 * sign * s_) for s_ in swing]
        run[f"LowerArm.{side}"] = [turned(f"LowerArm.{side}", -80) for _ in swing]
    run["Torso"] = [q_mul(q_x(14), q_y(12 * s_)) for s_ in swing]

    jump_t = [0.0, 0.2, 0.4]
    rise = [0.0, 1.0, 0.8]
    jump = {"Torso": [q_x(-6 * w) for w in rise]}
    for side in ("L", "R"):
        jump[f"Thigh.{side}"] = [turned(f"Thigh.{side}", -55 * w) for w in rise]
        jump[f"Shin.{side}"] = [turned(f"Shin.{side}", 70 * w) for w in rise]
        jump[f"UpperArm.{side}"] = [turned(f"UpperArm.{side}", -150 * w) for w in rise]
        jump[f"LowerArm.{side}"] = [turned(f"LowerArm.{side}", -10 * w) for w in rise]

    clips = [
        ("Idle", idle_t, idle),
        ("Walk", walk_t, walk),
        ("Run", run_t, run),
        ("Jump", jump_t, jump),
        ("Aim", aim_t, aim),
    ]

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
    lo = [min(p[i] for p in positions) for i in range(3)]
    hi = [max(p[i] for p in positions) for i in range(3)]
    a_pos = push(struct.pack(f"<{len(positions) * 3}f", *flat(positions)), len(positions), "VEC3", 5126, 34962, {"min": lo, "max": hi})
    a_nrm = push(struct.pack(f"<{len(normals) * 3}f", *flat(normals)), len(normals), "VEC3", 5126, 34962)
    a_jnt = push(struct.pack(f"<{len(joints) * 4}B", *flat((j, 0, 0, 0) for j in joints)), len(joints), "VEC4", 5121, 34962)
    a_wgt = push(struct.pack(f"<{len(joints) * 4}f", *flat((1.0, 0.0, 0.0, 0.0) for _ in joints)), len(joints), "VEC4", 5126, 34962)
    a_idx = push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
    a_ibm = push(struct.pack(f"<{len(bones) * 16}f", *flat(inverse_place(*places[n]) for n in names)), len(bones), "MAT4", 5126)

    animations = []
    for name, times, turns in clips:
        a_time = push(struct.pack(f"<{len(times)}f", *times), len(times), "SCALAR", 5126, None, {"min": [times[0]], "max": [times[-1]]})
        samplers, channels = [], []
        for bone, values in turns.items():
            out_ = push(struct.pack(f"<{len(values) * 4}f", *flat(values)), len(values), "VEC4", 5126)
            samplers.append({"input": a_time, "output": out_})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": names.index(bone), "path": "rotation"}})
        animations.append({"name": name, "samplers": samplers, "channels": channels})

    nodes = []
    for name, parent, t, r in bones:
        node = {"name": name, "translation": list(t), "rotation": list(r)}
        children = [names.index(b[0]) for b in bones if b[1] == name]
        if children:
            node["children"] = children
        nodes.append(node)
    nodes.append({"name": "States_body", "mesh": 0, "skin": 0})
    nodes.append({"name": "States", "children": [0, len(nodes) - 1]})
    doc = {
        "asset": {"version": "2.0", "generator": "examples/states/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": [len(nodes) - 1]}],
        "nodes": nodes,
        "meshes": [{"name": "States", "primitives": [{
            "attributes": {"POSITION": a_pos, "NORMAL": a_nrm, "JOINTS_0": a_jnt, "WEIGHTS_0": a_wgt},
            "indices": a_idx, "material": 0}]}],
        "materials": [{"name": "Clay", "pbrMetallicRoughness": {"baseColorFactor": [0.85, 0.55, 0.25, 1.0]}}],
        "skins": [{"name": "States", "joints": list(range(len(bones))), "inverseBindMatrices": a_ibm}],
        "animations": animations,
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
    path = os.path.join(out, "CH_States.glb")
    with open(path, "wb") as f:
        f.write(glb)
    sole = min(p[1] for p in positions)
    print(f"{path}: {len(positions)} corners, {len(indices) // 3} triangles, {len(bones)} bones; sole at y = {sole:.4f}, hips at {places['Hips'][0][1]:.4f}")


build()
