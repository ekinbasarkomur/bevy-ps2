#!/usr/bin/env python3
"""Writes assets/hamlet.glb: a small test scene in the same format Blender exports.

    python3 examples/scene/make-scene.py
    python3 examples/scene/make-scene.py --player tools/template/assets/level.glb

The second form adds an object named "Player" and leaves out the camera: it makes the
level of the starter game that `./x new` creates.

The example's scene is generated instead of drawn by hand so that every feature the
converter and the engine support appears in it and can be checked: parents, textures that
repeat, a cut-out texture, a see-through material, a double-sided one, vertex colours,
a camera, a sun, and two animations. A scene from Blender goes through exactly the same
path: export .glb into assets/ and ./x converts it.

Needs Pillow for the two small textures.
"""
import io, json, math, os, struct, sys
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
PLAYER = "--player" in sys.argv
TARGETS = [a for a in sys.argv[1:] if not a.startswith("--")]
doc = {
    "asset": {"version": "2.0", "generator": "bevy-ps2 make-scene.py"},
    "scene": 0,
    "scenes": [{"nodes": []}],
    "nodes": [],
    "meshes": [],
    "materials": [],
    "accessors": [],
    "bufferViews": [],
    "buffers": [{}],
    "images": [],
    "textures": [],
    "samplers": [{"wrapS": 10497, "wrapT": 10497}],
    "cameras": [],
    "animations": [],
    "extensionsUsed": ["KHR_lights_punctual"],
    "extensions": {"KHR_lights_punctual": {"lights": []}},
}
blob = bytearray()


def view(data):
    while len(blob) % 4:
        blob.append(0)
    doc["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)})
    blob.extend(data)
    return len(doc["bufferViews"]) - 1


def accessor(rows, kind, code="f", component=5126, bounds=False):
    width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[kind]
    flat = [v for row in rows for v in (row if width > 1 else [row])]
    entry = {
        "bufferView": view(struct.pack(f"<{len(flat)}{code}", *flat)),
        "componentType": component,
        "count": len(rows),
        "type": kind,
    }
    if bounds:
        entry["min"] = [min(r[i] for r in rows) for i in range(width)]
        entry["max"] = [max(r[i] for r in rows) for i in range(width)]
    doc["accessors"].append(entry)
    return len(doc["accessors"]) - 1


def texture(picture):
    out = io.BytesIO()
    picture.save(out, "PNG")
    doc["images"].append({"bufferView": view(out.getvalue()), "mimeType": "image/png"})
    doc["textures"].append({"source": len(doc["images"]) - 1, "sampler": 0})
    return len(doc["textures"]) - 1


def material(name, color=(1, 1, 1, 1), tex=None, **more):
    pbr = {"baseColorFactor": list(color), "metallicFactor": 0.0}
    if tex is not None:
        pbr["baseColorTexture"] = {"index": tex}
    doc["materials"].append({"name": name, "pbrMetallicRoughness": pbr, **more})
    return len(doc["materials"]) - 1


class Shape:
    """Triangles being collected for one material: corners are never shared between faces,
    so every face keeps its own flat normal, as a hard-edged Blender mesh exports."""

    def __init__(self):
        self.p, self.n, self.t, self.c, self.i = [], [], [], [], []

    def quad(self, a, b, c, d, uv=((0, 0), (1, 0), (1, 1), (0, 1)), colors=None):
        """Corners counter-clockwise seen from outside."""
        ux, uy, uz = (b[k] - a[k] for k in range(3))
        vx, vy, vz = (d[k] - a[k] for k in range(3))
        n = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx)
        length = math.sqrt(sum(x * x for x in n)) or 1.0
        n = tuple(x / length for x in n)
        base = len(self.p)
        self.p += [a, b, c, d]
        self.n += [n] * 4
        self.t += list(uv)
        self.c += list(colors or [(1, 1, 1, 1)] * 4)
        self.i += [base, base + 1, base + 2, base, base + 2, base + 3]

    def box(self, lo, hi, uv_scale=1.0):
        (x0, y0, z0), (x1, y1, z1) = lo, hi
        s = uv_scale
        side = ((0, s), (s, s), (s, 0), (0, 0))
        self.quad((x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1), side)  # front (+z)
        self.quad((x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0), side)  # back
        self.quad((x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1), side)  # right
        self.quad((x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0), side)  # left
        self.quad((x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0), side)  # top
        self.quad((x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1), side)  # bottom

    def primitive(self, mat, with_colors=False):
        attributes = {
            "POSITION": accessor(self.p, "VEC3", bounds=True),
            "NORMAL": accessor(self.n, "VEC3"),
            "TEXCOORD_0": accessor(self.t, "VEC2"),
        }
        if with_colors:
            attributes["COLOR_0"] = accessor(self.c, "VEC4")
        return {"attributes": attributes, "indices": accessor(self.i, "SCALAR", "H", 5123), "material": mat}


def mesh(name, *primitives):
    doc["meshes"].append({"name": name, "primitives": list(primitives)})
    return len(doc["meshes"]) - 1


def node(name, parent=None, **more):
    doc["nodes"].append({"name": name, **more})
    index = len(doc["nodes"]) - 1
    if parent is None:
        doc["scenes"][0]["nodes"].append(index)
    else:
        doc["nodes"][parent].setdefault("children", []).append(index)
    return index


def turn(axis, degrees):
    half = math.radians(degrees) / 2
    s = math.sin(half)
    return [axis[0] * s, axis[1] * s, axis[2] * s, math.cos(half)]


# --- Textures: planks (repeats over the ground and walls) and a picket fence with gaps.
planks = Image.new("RGBA", (64, 64))
draw = ImageDraw.Draw(planks)
for row in range(4):
    for col in range(2):
        shade = 150 + ((row * 37 + col * 53) % 5) * 12
        x0 = col * 32 + (16 if row % 2 else 0)
        for dx in (0, -64):
            draw.rectangle((x0 + dx, row * 16, x0 + dx + 30, row * 16 + 14), fill=(shade, shade - 30, shade - 70, 255))
for x in range(64):
    for y in range(64):
        if planks.getpixel((x, y))[3] == 0:
            planks.putpixel((x, y), (70, 50, 40, 255))
fence = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
draw = ImageDraw.Draw(fence)
for x in (2, 12, 22):
    draw.polygon([(x, 31), (x, 8), (x + 4, 2), (x + 8, 8), (x + 8, 31)], fill=(225, 215, 190, 255))
draw.rectangle((0, 14, 31, 17), fill=(190, 175, 150, 255))
draw.rectangle((0, 24, 31, 27), fill=(190, 175, 150, 255))

wood = material("Planks", tex=texture(planks))
roof_red = material("Roof", (0.75, 0.22, 0.18, 1))
grass = material("Grass", (0.35, 0.62, 0.30, 1))
pickets = material("Fence", tex=texture(fence), alphaMode="MASK", alphaCutoff=0.5, doubleSided=True)
glass = material("Pond", (0.25, 0.55, 0.9, 0.55), alphaMode="BLEND")
sail = material("Sail", (0.95, 0.93, 0.85, 1), doubleSided=True)
painted = material("Painted")

# --- Ground: one big quad, grass coloured, darker towards two corners by vertex colour.
ground = Shape()
ground.quad((-12, 0, 12), (12, 0, 12), (12, 0, -12), (-12, 0, -12),
            colors=[(1, 1, 1, 1), (0.7, 0.8, 0.7, 1), (1, 1, 1, 1), (0.7, 0.8, 0.7, 1)])
node("Ground", mesh=mesh("Ground", ground.primitive(grass, with_colors=True)))

# --- Hut: plank walls (texture repeats twice per wall) and a red roof: two materials.
walls = Shape()
walls.box((-1.5, 0, -1.5), (1.5, 2, 1.5), uv_scale=2.0)
roof = Shape()
apex = (0, 3.4, 0)
corners = [(-1.8, 2, 1.8), (1.8, 2, 1.8), (1.8, 2, -1.8), (-1.8, 2, -1.8)]
for k in range(4):
    a, b = corners[k], corners[(k + 1) % 4]
    roof.quad(a, b, apex, apex)  # a triangle written as a quad with two corners together
hut = node("Hut", mesh=mesh("Hut", walls.primitive(wood), roof.primitive(roof_red)), translation=[-4, 0, -1])

# --- Fence: three panels in front of the hut, a cut-out texture seen from both sides.
panel = Shape()
panel.quad((-3, 0, 0), (3, 0, 0), (3, 1, 0), (-3, 1, 0), uv=((0, 1), (6, 1), (6, 0), (0, 0)))
node("Fence", parent=hut, mesh=mesh("Fence", panel.primitive(pickets)), translation=[0, 0, 3])

# --- Windmill: tower, a hub that turns, four sails as children of the hub.
tower = Shape()
tower.box((-0.6, 0, -0.6), (0.6, 4, 0.6), uv_scale=1.0)
mill = node("Mill", mesh=mesh("Tower", tower.primitive(wood)), translation=[4, 0, -2])
hub_shape = Shape()
hub_shape.box((-0.25, -0.25, -0.25), (0.25, 0.25, 0.25))
hub = node("Hub", parent=mill, mesh=mesh("Hub", hub_shape.primitive(roof_red)), translation=[0, 3.6, 0.9])
blade = Shape()
blade.quad((-0.35, 0.3, 0), (0.35, 0.3, 0), (0.35, 2.6, 0), (-0.35, 2.6, 0))
blade_mesh = mesh("Sail", blade.primitive(sail))
for k in range(4):
    node(f"Sail.{k}", parent=hub, mesh=blade_mesh, rotation=turn((0, 0, 1), 90 * k))

# --- Pond: a see-through blue sheet just above the ground.
pond = Shape()
pond.quad((-2, 0, 1.5), (2, 0, 1.5), (2, 0, -1.5), (-2, 0, -1.5))
node("Pond", mesh=mesh("Pond", pond.primitive(glass)), translation=[0.5, 0.05, 4])

# --- Lantern: a small box painted with vertex colours, bobbing above the pond.
lamp = Shape()
lamp.box((-0.3, -0.3, -0.3), (0.3, 0.3, 0.3))
lamp.c = [((1.0, 0.85, 0.3, 1) if p[1] > 0 else (0.9, 0.35, 0.1, 1)) for p in lamp.p]
lantern = node("Lantern", mesh=mesh("Lantern", lamp.primitive(painted, with_colors=True)), translation=[0.5, 1.2, 4])

# --- Camera and sun. A glTF camera looks along its own −z, a sun shines along its −z.
if PLAYER:
    # The starter game brings its own camera; it needs someone to follow: a little
    # figure of two boxes, facing −z.
    figure = Shape()
    figure.box((-0.3, 0.0, -0.2), (0.3, 1.1, 0.2))
    head = Shape()
    head.box((-0.22, 1.15, -0.22), (0.22, 1.6, 0.22))
    coat = material("Coat", (0.2, 0.35, 0.8, 1))
    skin = material("Skin", (0.95, 0.75, 0.6, 1))
    node("Player", mesh=mesh("Player", figure.primitive(coat), head.primitive(skin)), translation=[0, 0, 7])
else:
    doc["cameras"].append({"type": "perspective", "perspective": {"yfov": math.radians(50), "znear": 0.5, "zfar": 60.0}})
    node("Camera", camera=0, translation=[0, 4.5, 13], rotation=turn((1, 0, 0), -16))
doc["extensions"]["KHR_lights_punctual"]["lights"].append({"type": "directional", "color": [1, 1, 1], "intensity": 3.0})
node("Sun", rotation=turn((1, 0.35, 0), -55), extensions={"KHR_lights_punctual": {"light": 0}})


def animation(name, target, path, times, values, kind):
    sampler = {"input": accessor(times, "SCALAR", bounds=False), "output": accessor(values, kind), "interpolation": "LINEAR"}
    doc["accessors"][sampler["input"]].update(min=[min(times)], max=[max(times)])
    doc["animations"].append({
        "name": name,
        "samplers": [sampler],
        "channels": [{"sampler": 0, "target": {"node": target, "path": path}}],
    })


# One full turn of the hub in 4 seconds (a key every eighth of a turn), and a 2 second bob.
animation("Spin", hub, "rotation", [k * 0.5 for k in range(9)], [turn((0, 0, 1), -45 * k) for k in range(9)], "VEC4")
animation("Bob", lantern, "translation", [0.0, 1.0, 2.0], [(0.5, 1.2, 4), (0.5, 1.9, 4), (0.5, 1.2, 4)], "VEC3")

doc["buffers"][0]["byteLength"] = len(blob)
text = json.dumps(doc, separators=(",", ":")).encode()
text += b" " * (-len(text) % 4)
blob += b"\0" * (-len(blob) % 4)
out = TARGETS[0] if TARGETS else os.path.join(HERE, "assets", "hamlet.glb")
if not doc["cameras"]:
    del doc["cameras"]
with open(out, "wb") as f:
    f.write(struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(blob)))
    f.write(struct.pack("<II", len(text), 0x4E4F534A) + text)
    f.write(struct.pack("<II", len(blob), 0x004E4942) + bytes(blob))
print(f"wrote {out}: {os.path.getsize(out)} bytes")
