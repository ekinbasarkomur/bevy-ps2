#!/usr/bin/env python3
"""Makes this example's assets: a small playground in which every object says in its
custom properties what it does, a machine that swings a blade, and five sounds.

Everything is written as Blender's glTF export writes it, and every property is one that
can be typed in Blender's Custom Properties panel, or picked in the add-on's. The shapes
are boxes and the sounds are computed: all of it is this example's own.

  assets/levels/LVL_Playground.glb   the playground, 26 metres by 12; its families, in
                                     the order of the code below: hits, a character,
                                     following, touching and coming back
  assets/levels/LVL_Annexe.glb       a second floor, far off: with two levels in memory
                                     a character has to be told which one it walks on
  assets/props/PROP_Swinger.glb      a post with an arm that swings a blade
  assets/sounds/*.wav                a sound for each property that plays one

Lengths are in metres. Places are the game's (x right, y up, z towards the viewer); the
three numbers of `HitHalf` and `ColliderHalf` are typed as in Blender: width, depth, height.

Run from anywhere: `python3 examples/playground/make-assets.py`.
"""
import json, math, os, random, struct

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
        self.cameras, self.animations = [], []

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

    def camera(self, name, at, look_at, extras):
        """A camera at `at`, turned to look at `look_at`: a glTF camera looks along its -z."""
        way = [b - a for a, b in zip(at, look_at)]
        yaw = math.atan2(-way[0], -way[2]) / 2
        pitch = math.atan2(way[1], math.hypot(way[0], way[2])) / 2
        turn = [math.cos(yaw) * math.sin(pitch), math.sin(yaw) * math.cos(pitch), -math.sin(yaw) * math.sin(pitch), math.cos(yaw) * math.cos(pitch)]
        self.cameras.append({"type": "perspective", "perspective": {"yfov": math.radians(45), "znear": 0.3, "zfar": 60.0}})
        node = self.nodes[self.node(name, at, extras=extras)]
        node["rotation"], node["camera"] = turn, len(self.cameras) - 1

    def turning(self, name, node, keys):
        """An animation that turns `node` about the upright axis: (seconds, degrees) keys."""
        times = [t for t, _ in keys]
        turns = [x for _, d in keys for x in (0.0, math.sin(math.radians(d) / 2), 0.0, math.cos(math.radians(d) / 2))]
        a = self.push(struct.pack(f"<{len(times)}f", *times), len(times), "SCALAR", 5126, None, {"min": [times[0]], "max": [times[-1]]})
        b = self.push(struct.pack(f"<{len(turns)}f", *turns), len(keys), "VEC4", 5126, None)
        self.nodes[node]["rotation"] = turns[:4]
        self.animations.append({"name": name, "samplers": [{"input": a, "output": b}], "channels": [{"sampler": 0, "target": {"node": node, "path": "rotation"}}]})

    def write(self, folder, name):
        doc = {
            "asset": {"version": "2.0", "generator": "examples/playground/make-assets.py"},
            "scene": 0,
            "scenes": [{"name": name, "nodes": self.roots}],
            "nodes": self.nodes,
            "meshes": self.meshes,
            "materials": self.materials,
            "buffers": [{"byteLength": len(self.blob)}],
            "bufferViews": self.views,
            "accessors": self.accessors,
        }
        if self.cameras:
            doc["cameras"] = self.cameras
        if self.animations:
            doc["animations"] = self.animations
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


WOOD, STONE, GRASS = (150, 110, 70), (150, 150, 155), (95, 140, 85)
# What a collider is: one bit each. The game's numbers, as `Layers` and `Mask` have them.
TARGET, HERO = 2, 4

level = File()
# -- The ground, and what is solid for a character: `ColliderMarker`. An object with it is
#    not drawn, so each has a drawn twin.
for name, low, high, color in [
    ("Ground", (-11, -0.2, -6), (15, 0, 6), GRASS),
    ("Kerb", (2, 0, 1), (3.2, 0.4, 3), STONE),
    ("Wall", (5, 0, 1), (5.3, 1.5, 3), WOOD),
    ("Roof", (8, 2.2, 2.6), (10, 2.4, 4.6), WOOD),
]:
    level.box(name, low, high, color)
    level.box(name + ".Solid", low, high, color, extras={"ColliderMarker": True})
for x in (8.1, 9.9):
    level.box(f"Pillar{x}", (-0.1, 0, -0.1), (0.1, 2.2, 0.1), WOOD, at=(x, 0, 2.7))

# -- Hits ---------------------------------------------------------------------------------
level.node("Machine", (-7, 0, -2), extras={"PropSpawn": "Swinger"})
guard = level.box("Guard", (-0.3, -0.65, -0.2), (0.3, 0.35, 0.2), (190, 80, 70), at=(-7, 0.65, -3), extras={
    "Collider": 0.35, "Layers": TARGET, "Mask": 0,
    "Health": 10, "KnockOnHit": 1.0,
    "SoundOnHit": "sounds/thud", "HitSoundVolume": 160,
    "BurstOnHit": "Sparks", "HitBurstCount": 6,
    "FlashOnHit": [1.0, 1.0, 1.0], "FlashSeconds": 0.15,
    "SoundOnDeath": "sounds/groan", "DeathSoundVolume": 200,
    "BurstOnDeath": "Smoke", "DeathBurstCount": 12,
    "ComeBack": 1.0, "ComeBackAt": "GuardPost",
})
level.box("Head", (-0.18, -0.18, -0.18), (0.18, 0.18, 0.18), (235, 200, 160), at=(0, 0.85, 0), parent=guard, extras={
    "Collider": 0.2, "Layers": TARGET, "Mask": 0, "Hurtbox": "Guard", "HurtScale": 2.0,
})
level.node("GuardPost", (-7, 0.65, -3))
level.box("Ram", (-0.15, 0, -0.15), (0.15, 1.2, 0.15), (90, 90, 110), at=(-3.5, 0, -1.6))
level.node("RamArea", (-3.5, 0.5, -2.4), extras={
    "Hitbox": 1.0, "HitHalf": [0.5, 0.8, 0.4], "Damage": 1.0, "DamageKind": 1, "Knock": 1.5, "Mask": TARGET,
    "HitboxWindow": "timed", "HitboxFrom": 0.2, "HitboxTo": 0.5,
})
level.box("Crate", (-0.4, -0.4, -0.4), (0.4, 0.4, 0.4), WOOD, at=(-3.5, 0.4, -3), extras={
    "Collider": 0.4, "ColliderHalf": [0.4, 0.4, 0.4], "Layers": TARGET, "Mask": 0,
    "Health": 3, "KnockOnHit": 1.0, "SoundOnHit": "sounds/knock", "HitSoundVolume": 90,
    "ComeBack": 0.5, "ComeBackAt": "CrateSpot",
})
level.node("CrateSpot", (-3.5, 0.4, -3))
# The particle emitters the bursts name. `Puff` is the game's own property.
level.node("Sparks", (0, 0, 0), extras={"Puff": [1.0, 0.85, 0.35]})
level.node("Smoke", (0, 0, 0), extras={"Puff": [0.35, 0.35, 0.4]})
# This one throws 24 at once and is removed when the last of them is gone.
level.node("Firecracker", (-5, 0.3, 1), extras={"Puff": [1.0, 0.4, 0.3], "PuffNow": 24, "DespawnWhenFinished": True})

# -- A character --------------------------------------------------------------------------
hero = level.node("Hero", (0, 0, 2), extras={
    "Character": True, "Radius": 0.25, "Height": 1.6, "Step": 0.45, "Jump": 6.0,
    "MoveIntent": True, "WalkSpeed": 3.0, "RunSpeed": 5.0, "FaceMovement": 6.0,
    "Momentum": True, "Acceleration": 12.0, "Deceleration": 18.0, "AirControl": 0.3,
    "Player": 1, "MoveRelativeTo": "Camera", "WalkOn": True,
    "Collider": 0.3, "Layers": HERO, "Mask": 0, "Health": 5, "Invulnerable": 0.4,
})
level.box("Hero.Body", (-0.22, 0, -0.15), (0.22, 1.15, 0.15), (70, 110, 190), parent=hero)
level.box("Hero.Head", (-0.17, 1.2, -0.17), (0.17, 1.55, 0.17), (235, 200, 160), parent=hero)
level.box("Hero.Nose", (-0.05, 1.3, -0.25), (0.05, 1.4, -0.17), (200, 120, 100), parent=hero)

# -- Following ----------------------------------------------------------------------------
level.camera("Camera", (5, 4, 9), (0, 1, 2), {"FollowCamera": "Hero", "CameraDistance": 6.0, "CameraHeight": 3.0})
level.box("Drone", (-0.2, -0.1, -0.2), (0.2, 0.1, 0.2), (240, 200, 70), at=(-0.8, 1.9, 2.4), extras={
    "Follow": "Hero", "Stiffness": 5.0, "Damping": 0.3, "GroundProbe": 5.0, "WalkOn": True,
})
# Sunk 0.7 metres into the ground: found only because its look down begins higher up.
level.box("Boulder", (-0.6, -0.6, -0.6), (0.6, 1.0, 0.6), STONE, at=(-1.5, -0.7, -2), extras={"GroundProbe": 0.5, "Lift": 0.9, "WalkOn": True})
# The strip at the bottom of the screen is a 2D world. Its camera follows an empty that
# goes round 60 units from a hub; on the strip a unit is a pixel.
hub = level.node("Hub", (0, 0, 0), extras={"Rotate": 0.8})
level.node("Pin", (60, 0, 0), parent=hub)
level.node("StripCamera", (0, 0, 0), extras={"Follow2d": "Pin", "FollowSpeed": 30.0})

# -- Touching and healing -----------------------------------------------------------------
level.box("Thorns", (-0.5, 0, -0.5), (0.5, 0.25, 0.5), (60, 100, 50), at=(6.4, 0, 3.6), extras={
    "Blast": 0.7, "BlastDamage": 1.0, "BlastEdge": 1.0, "BlastEvery": 0.5, "BlastMask": HERO,
})
level.box("Doorway", (-0.2, 0, -1), (0.2, 2, 1), WOOD, at=(7.6, 0, 3.6), extras={
    "Trigger": "box", "Layers": 0, "Mask": HERO, "SoundOnEnter": "sounds/chime", "EnterSoundVolume": 140,
})
for z in (2.5, 4.7):  # (a trigger is not drawn: these are the door's posts)
    level.box(f"Doorpost{z}", (-0.1, 0, -0.1), (0.1, 2, 0.1), WOOD, at=(7.6, 0, z))
dew = level.node("Dew", (11, 0.3, 3.6), extras={"Trigger": "sphere", "Layers": 0, "Mask": HERO, "HealOnTouch": 2.0})
level.nodes[dew]["scale"] = [0.4, 0.4, 0.4]
level.box("Dew.Drop", (-0.4, -0.4, -0.4), (0.4, 0.4, 0.4), (90, 170, 240), parent=dew)
level.write("levels", "LVL_Playground")

annexe = File()
annexe.box("Floor", (38, -0.2, -2), (42, 0, 2), STONE)
annexe.box("Floor.Solid", (38, -0.2, -2), (42, 0, 2), STONE, extras={"ColliderMarker": True})
annexe.write("levels", "LVL_Annexe")

# -- The machine that swings ----------------------------------------------------------------
swinger = File()
root = swinger.box("Swinger", (-0.12, 0, -0.12), (0.12, 1.7, 0.12), (90, 90, 110), extras={"Collider": 0.3, "Layers": TARGET, "Mask": 0})
# The two events by which the hit area goes on and off, and one for the sound and the dust.
arm = swinger.node("Arm", (0, 1.5, 0), parent=root, extras={
    "Event.Swing.cut_on": 0.4, "Event.Swing.cut_off": 0.7, "Event.Swing.swish": 0.4,
    "SoundOnEvent": "sounds/swish", "SoundEvent": "swish", "EventSoundVolume": 120,
})
swinger.box("Blade", (-0.03, -0.03, -1.35), (0.03, 0.03, -0.15), (220, 220, 230), parent=arm)
swinger.node("Edge", (0, 0, -0.15), parent=arm, extras={
    "Hitbox": 0.05, "HitLength": 1.2, "Damage": 2.0, "Knock": 0.8, "HitOwner": "Swinger", "Mask": TARGET,
    "HitboxWindow": "cut_on", "HitboxWindowOff": "cut_off",
})
swinger.node("Tip", (0, 0, -1.35), parent=arm, extras={"BurstOnEvent": "Dust", "BurstEvent": "swish", "EventBurstCount": 3})
swinger.node("Dust", (0, 0, 0), parent=root, extras={"Puff": [0.8, 0.7, 0.5]})
swinger.turning("Swing", arm, [(0.0, -80.0), (0.4, -80.0), (0.7, 60.0), (1.1, 60.0), (1.5, -80.0)])
swinger.write("props", "PROP_Swinger")


# -- The sounds: 22 050 Hz, 16 bits, one channel. -----------------------------------------
def wav(name, seconds, sample):
    rate = 22050
    count = int(rate * seconds)
    data = b"".join(struct.pack("<h", int(16000 * (1 - i / count) ** 2 * sample(i / rate))) for i in range(count))
    head = b"RIFF" + struct.pack("<I", 36 + len(data)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, rate, rate * 2, 2, 16)
    out = os.path.join(here, "assets", "sounds")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, name + ".wav"), "wb") as f:
        f.write(head + b"data" + struct.pack("<I", len(data)) + data)
    print(f"assets/sounds/{name}.wav: {44 + len(data):,} bytes")


tone = lambda hertz: lambda t: math.sin(math.tau * hertz * t)
noise = random.Random(7)
hiss = lambda t: noise.uniform(-1, 1)
wav("thud", 0.12, lambda t: 0.5 * tone(110)(t) + 0.5 * hiss(t))
wav("knock", 0.08, tone(300))
wav("swish", 0.15, hiss)
wav("groan", 0.35, tone(150))
wav("chime", 0.4, tone(880))
