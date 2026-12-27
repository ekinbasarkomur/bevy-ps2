#!/usr/bin/env python3
"""Makes this example's character, assets/characters/CH_Doll.glb, and src/rest.rs, where
the ragdoll's points are at rest.

The doll is the figure of examples/climb (made the same way): thirteen bones,
laid out as Blender lays out a person (each bone's own y axis runs along it, from its
head to its tail):

    Root ─ Hips ─ Torso ─ Head
                │       ├ UpperArm.L ─ LowerArm.L
                │       └ UpperArm.R ─ LowerArm.R
                ├ Thigh.L ─ Shin.L ─ Foot.L
                └ Thigh.R ─ Shin.R ─ Foot.R

The arms hang down at rest, the elbows a little bent; there are no hand bones (as in
many small characters): the hand is a box at the end of the forearm, `HAND` along it.
Each box hangs on one bone. Two animations: "Stand" (still) and "March" (each knee
lifted in turn, on the spot). There is no falling animation: when it goes limp, the
ragdoll's points turn its bones.

src/rest.rs has the seventeen points of the ragdoll where they are at rest, worked out
from the same armature: the heads of the bones, the top of the head, the middle of each
hand and the tip of each foot.

Everything is original and generated here, so the repository needs no modelling
program to reproduce it. Run from anywhere: `python3 examples/ragdoll/make-assets.py`.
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

    # Animations: times and the turns of the four leg bones.
    def lifted(lift):
        return q_x(REST_THIGH - 40 * lift), q_x(REST_SHIN + 70 * lift)

    times = [0.0, 0.4, 0.8, 1.2, 1.6]
    lifts = {"L": [0, 1, 0, 0, 0], "R": [0, 0, 0, 1, 0]}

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
    one = push(struct.pack("<f", 0.0), 1, "SCALAR", 5126, None, {"min": [0.0], "max": [0.0]})
    stand_samplers, stand_channels = [], []
    for name, parent, t, r in bones:
        if name.startswith(("Thigh", "Shin", "UpperArm", "LowerArm")):
            out_ = push(struct.pack("<4f", *r), 1, "VEC4", 5126)
            stand_samplers.append({"input": one, "output": out_})
            stand_channels.append({"sampler": len(stand_samplers) - 1, "target": {"node": names.index(name), "path": "rotation"}})
    animations.append({"name": "Stand", "samplers": stand_samplers, "channels": stand_channels})
    a_time = push(struct.pack(f"<{len(times)}f", *times), len(times), "SCALAR", 5126, None, {"min": [times[0]], "max": [times[-1]]})
    samplers, channels = [], []
    for side in ("L", "R"):
        thigh = [lifted(l)[0] for l in lifts[side]]
        shin = [lifted(l)[1] for l in lifts[side]]
        for bone, values in ((f"Thigh.{side}", thigh), (f"Shin.{side}", shin)):
            out_ = push(struct.pack(f"<{len(values) * 4}f", *flat(values)), len(values), "VEC4", 5126)
            samplers.append({"input": a_time, "output": out_})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": names.index(bone), "path": "rotation"}})
    animations.append({"name": "March", "samplers": samplers, "channels": channels})

    nodes = []
    for name, parent, t, r in bones:
        node = {"name": name, "translation": list(t), "rotation": list(r)}
        children = [names.index(b[0]) for b in bones if b[1] == name]
        if children:
            node["children"] = children
        nodes.append(node)
    nodes.append({"name": "Doll_body", "mesh": 0, "skin": 0})
    nodes.append({"name": "Doll", "children": [0, len(nodes) - 1]})
    doc = {
        "asset": {"version": "2.0", "generator": "examples/ragdoll/make-assets.py"},
        "scene": 0,
        "scenes": [{"name": "Scene", "nodes": [len(nodes) - 1]}],
        "nodes": nodes,
        "meshes": [{"name": "Doll", "primitives": [{
            "attributes": {"POSITION": a_pos, "NORMAL": a_nrm, "JOINTS_0": a_jnt, "WEIGHTS_0": a_wgt},
            "indices": a_idx, "material": 0}]}],
        "materials": [{"name": "Clay", "pbrMetallicRoughness": {"baseColorFactor": [0.85, 0.55, 0.25, 1.0]}}],
        "skins": [{"name": "Doll", "joints": list(range(len(bones))), "inverseBindMatrices": a_ibm}],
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
    path = os.path.join(out, "CH_Doll.glb")
    with open(path, "wb") as f:
        f.write(glb)
    sole = min(p[1] for p in positions)
    print(f"{path}: {len(positions)} corners, {len(indices) // 3} triangles, {len(bones)} bones; sole at y = {sole:.4f}, hips at {places['Hips'][0][1]:.4f}")



# -- the ragdoll's points at rest ----------------------------------------------------
def write_rest():
    places = world_places(armature())

    def along(bone, length):
        p, r = places[bone]
        return add(p, q_rotate(r, (0, length, 0)))

    points = [
        ("PELVIS", places["Hips"][0]),
        ("NECK", places["Head"][0]),
        ("HEAD", along("Head", 0.22)),
    ]
    for side in ("L", "R"):
        points += [
            (f"SHOULDER_{side}", places[f"UpperArm.{side}"][0]),
            (f"ELBOW_{side}", places[f"LowerArm.{side}"][0]),
            (f"HAND_{side}", along(f"LowerArm.{side}", HAND)),
        ]
    for side in ("L", "R"):
        points += [
            (f"HIP_{side}", places[f"Thigh.{side}"][0]),
            (f"KNEE_{side}", places[f"Shin.{side}"][0]),
            (f"ANKLE_{side}", places[f"Foot.{side}"][0]),
            (f"TOE_{side}", along(f"Foot.{side}", 0.16)),
        ]
    lines = [
        "//! Made by make-assets.py (run it again rather than editing this): the ragdoll's",
        "//! points with the doll standing at rest, in its own space (feet at the origin,",
        "//! facing +z).",
        "use bevy_math::Vec3;",
        "",
    ]
    for n, (name, _) in enumerate(points):
        lines.append(f"pub const {name}: usize = {n};")
    lines += ["", f"pub const POINTS: usize = {len(points)};", "", "pub const REST: [Vec3; POINTS] = ["]
    for name, p in points:
        lines.append(f"    Vec3::new({p[0]:.4f}, {p[1]:.4f}, {p[2]:.4f}), // {name}")
    lines += ["];", ""]
    path = os.path.join(here, "src", "rest.rs")
    with open(path, "w") as f:
        f.write("\n".join(lines))
    print(f"{path}: {len(points)} points")


build()
write_rest()
