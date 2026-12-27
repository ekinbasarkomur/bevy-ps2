"""Builds this example's city in Blender and exports it. Run by make-city.sh:

    blender -b --factory-startup --python make-city.py -- <work-folder>

It makes `art/City.blend` the way a person would with the add-on (tools/blender/
bevy_ps2_props): collections named for their roles, copies of props placed as collection
instances, and every value written as the custom property the add-on's panel writes.
Then it exports each collection with the settings the converter expects.

    PROP_Block            an office block: `Block`, and by hand `Block_LOD1`, `Block_LOD2`
    PROP_Tower            the landmark, and its coarser versions as collections of their
    PROP_Tower_LOD1       own: three files, read one at a time by distance
    PROP_Tower_LOD2
    PROP_Rotunda          a round hall of 1,488 triangles: the converter makes its versions
    PROP_Car, PROP_Bin, PROP_Lamp
    CH_Walker             a figure on three bones, with the animations Walk and Idle
    LVL_City_0x0 ...      eight tiles of 128 m, four by two: the ground three times (cut
    COL_City_0x0 ...      into pieces of 64, 32 and 16 m) and markers for everything else

The city is laid out whole in the .blend, each tile where it is in the world. A tile's
file must be modelled round the tile's own middle (docs/tiles.md), so for the export
each tile is moved to the origin and back: the add-on's "Export for bevy-ps2" does not
know about tiles and would export them where they stand.

Everything here is original: plain boxes, a cylinder and a picture of a window made of
numbers. Places are in the game's plan (x east, z south, metres) and turned to Blender's
axes (x, -z, up) where objects are made.
"""
import math
import os
import random
import shutil
import sys

import bpy

ARGS = sys.argv[sys.argv.index("--") + 1 :]
WORK = ARGS[0]
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.append(os.path.join(ROOT, "tools", "blender"))
import bevy_ps2_props  # noqa: E402
from bevy_ps2_props import core  # noqa: E402

# -- The plan ---------------------------------------------------------------------------
TILE = 128.0
TILES = [(x, y) for y in range(2) for x in range(4)]
# Streets run along these lines of a tile (and along its east and south edges, which
# are the next tile's west and north). A street is 8 m of road and 4 m of pavement on
# each side; the blocks between are 48 m.
LINES = (-64.0, 0.0, 64.0)
BLOCKS = [(-32.0, -32.0), (32.0, -32.0), (-32.0, 32.0), (32.0, 32.0)]
# The distances, in metres. The game's own (examples/city/src/lib.rs): draw 80,
# spawn 100, load 228.
BUILDING_SPAWN = 220.0
CAR_SPAWN, CAR_DRAW = 120.0, 40.0
BIN_SPAWN, BIN_DRAW = 40.0, 30.0
SQUARE_BIN_SPAWN, SQUARE_BIN_DRAW = 90.0, 70.0
LAMP_DRAW = 45.0
CROWD_SPAWN = 60.0
# Where a block's and the rotunda's coarser versions take over: a third and two thirds
# of the game's draw distance.
LOD_NEAR, LOD_FAR = 27.0, 53.0
# The square (its block's middle in the world), and the two towers with the distances
# where each one's versions change.
SQUARE = (96.0, 32.0)
# The block whose car the tour waits for, and how far along its round that car starts.
WATCHED_CAR = (160.0, 32.0)
WATCHED_CAR_AHEAD = 213.0
TOWERS = {(288.0, -32.0): "50,110", (352.0, 32.0): "30,60"}
PAINTS = [(232, 226, 214), (214, 200, 180), (196, 208, 220), (222, 196, 176), (204, 214, 196), (236, 232, 236)]
CAR_PAINTS = [(200, 60, 50), (60, 110, 200), (235, 200, 60), (240, 240, 240), (70, 160, 110)]

rng = random.Random(7)


def at(x, z, up=0.0):
    """A place of the plan in Blender's axes."""
    return (x, -z, up)


# -- Collections, objects, properties -----------------------------------------------------
def collection(name):
    made = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(made)
    return made


def put(thing, **values):
    """Sets fields the way the panel does: the right form and editor for each type."""
    for name, value in values.items():
        core.write(thing, core.entry_for(thing, name) or {"name": name}, value)


def colour(r, g, b):
    """A colour field's value, as Blender keeps one: three numbers from 0 to 1."""
    return [r / 255.0, g / 255.0, b / 255.0]


def empty(name, home, place, shape="PLAIN_AXES", size=1.0):
    thing = bpy.data.objects.new(name, None)
    thing.location, thing.empty_display_type, thing.empty_display_size = place, shape, size
    home.objects.link(thing)
    return thing


def copy_of(prop, name, home, place, scale=(1.0, 1.0, 1.0), turn=0.0):
    """A collection instance: a copy of a prop."""
    thing = bpy.data.objects.new(name, None)
    thing.instance_type, thing.instance_collection = "COLLECTION", prop
    thing.location, thing.scale, thing.rotation_euler = place, scale, (0.0, 0.0, turn)
    home.objects.link(thing)
    return thing


# -- Materials ----------------------------------------------------------------------------
def material(name):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    return made, made.node_tree.nodes["Principled BSDF"]


def painted_material():
    """The colours painted on the corners (a colour attribute) into the base colour."""
    made, shader = material("Painted")
    paint = made.node_tree.nodes.new("ShaderNodeVertexColor")
    paint.layer_name = "Color"
    made.node_tree.links.new(paint.outputs["Color"], shader.inputs["Base Color"])
    return made


def facade_material():
    """A wall with one window: 32 by 32 pixels, repeated over a block's sides."""
    side = 32
    wall, frame, glass, shine = (236, 232, 224), (120, 118, 112), (70, 92, 124), (120, 150, 185)
    pixels = []
    for y in range(side):
        for x in range(side):
            inside = 6 <= x < 26 and 7 <= y < 27
            edge = inside and (x in (6, 25, 15, 16) or y in (7, 26))
            rgb = wall if not inside else frame if edge else shine if (x - y) in (2, 3, 4) else glass
            pixels += [rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0, 1.0]
    picture = bpy.data.images.new("Facade", side, side)
    picture.pixels = pixels
    picture.pack()
    made, shader = material("Facade")
    node = made.node_tree.nodes.new("ShaderNodeTexImage")
    node.image, node.interpolation = picture, "Closest"
    made.node_tree.links.new(node.outputs["Color"], shader.inputs["Base Color"])
    return made


# -- Meshes ---------------------------------------------------------------------------------
# The six sides of a box as picks of its corners (low 0 or high 1 along x, y, z),
# anticlockwise seen from outside, with the side's normal.
SIDES = [
    ((1, 0, 0), [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)]),
    ((-1, 0, 0), [(0, 1, 0), (0, 0, 0), (0, 0, 1), (0, 1, 1)]),
    ((0, 1, 0), [(1, 1, 0), (0, 1, 0), (0, 1, 1), (1, 1, 1)]),
    ((0, -1, 0), [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)]),
    ((0, 0, 1), [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)]),
    ((0, 0, -1), [(0, 1, 0), (1, 1, 0), (1, 0, 0), (0, 0, 0)]),
]


class Shape:
    """A mesh in the making: quads and triangles with a colour and texture coordinates
    for each corner."""

    def __init__(self):
        self.points, self.faces, self.colours, self.uvs = [], [], [], []

    def face(self, corners, rgb=(255, 255, 255), uvs=None):
        first = len(self.points)
        self.points += corners
        self.faces.append(list(range(first, first + len(corners))))
        self.colours.append(rgb)
        self.uvs.append(uvs or [(0.03, 0.03)] * len(corners))

    def box(self, low, high, rgb=(255, 255, 255), windows=None, bottom=False):
        """A box. With `windows` = (metres a bay, metres a floor) its four walls repeat
        the facade's picture; everything else shows the picture's plain wall."""
        for normal, picks in SIDES:
            if normal == (0, 0, -1) and not bottom:
                continue
            corners = [tuple(high[i] if pick[i] else low[i] for i in range(3)) for pick in picks]
            uvs = None
            if windows and normal[2] == 0:
                across = 1 if normal[0] else 0
                bays = max(1, round((high[across] - low[across]) / windows[0]))
                floors = max(1, round((high[2] - low[2]) / windows[1]))
                uvs = [(bays * (0 if n in (0, 3) else 1), floors * (0 if n < 2 else 1)) for n in range(4)]
            self.face(corners, rgb, uvs)

    def make(self, name, home, material_, smooth=False, textured=False):
        """The object. Painted corners (a colour attribute) unless `textured`, which
        gives it texture coordinates instead."""
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.points, [], self.faces)
        paint = None if textured else mesh.color_attributes.new("Color", "BYTE_COLOR", "CORNER")
        cloth = mesh.uv_layers.new(name="UVMap") if textured else None
        for polygon, rgb, uvs in zip(mesh.polygons, self.colours, self.uvs):
            polygon.use_smooth = smooth
            for n, loop in enumerate(polygon.loop_indices):
                if paint:
                    paint.data[loop].color_srgb = (rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0, 1.0)
                else:
                    cloth.data[loop].uv = uvs[n]
        mesh.materials.append(material_)
        mesh.update()
        thing = bpy.data.objects.new(name, mesh)
        home.objects.link(thing)
        return thing


def block_shapes():
    """The office block, 16 m by 16 m and 14 m high: as fine as it gets, and two
    coarser versions made by hand."""
    bay = (4.0, 3.25)
    fine = Shape()
    fine.box((-8.3, -8.3, 0.0), (8.3, 8.3, 1.0), (170, 168, 160))  # the plinth
    fine.box((-8.0, -8.0, 1.0), (8.0, 8.0, 14.0), windows=bay)  # the walls
    fine.box((-8.4, -8.4, 14.0), (8.4, 8.4, 14.5), (200, 198, 190))  # the cornice
    fine.box((-3.0, -2.0, 14.5), (2.0, 2.0, 16.7), (150, 150, 150))  # the roof hut
    fine.box((4.0, 3.0, 14.5), (6.0, 5.0, 15.7), (120, 124, 130))  # the cooler
    fine.box((-2.0, -9.5, 3.2), (2.0, -8.0, 3.5), (120, 118, 112))  # the canopy
    fine.box((-1.2, -8.15, 1.0), (1.2, -8.0, 3.2), (70, 60, 50))  # the door
    for x in (-8.2, 7.4):  # a pilaster at each corner
        for y in (-8.2, 7.4):
            fine.box((x, y, 1.0), (x + 0.8, y + 0.8, 14.0), (210, 208, 200))
    for along in (-4.0, 0.0, 4.0):  # a fin between the bays, on every side
        fine.box((along - 0.15, -8.25, 4.0), (along + 0.15, -8.0, 14.0), (200, 198, 190))
        fine.box((along - 0.15, 8.0, 1.0), (along + 0.15, 8.25, 14.0), (200, 198, 190))
        fine.box((-8.25, along - 0.15, 1.0), (-8.0, along + 0.15, 14.0), (200, 198, 190))
        fine.box((8.0, along - 0.15, 1.0), (8.25, along + 0.15, 14.0), (200, 198, 190))
    middle = Shape()
    middle.box((-8.0, -8.0, 0.0), (8.0, 8.0, 14.0), windows=(4.0, 3.5))
    middle.box((-8.4, -8.4, 14.0), (8.4, 8.4, 14.5), (200, 198, 190))
    middle.box((-3.0, -2.0, 14.5), (2.0, 2.0, 16.7), (150, 150, 150))
    coarse = Shape()
    coarse.box((-8.0, -8.0, 0.0), (8.0, 8.0, 14.5), windows=(4.0, 3.625))
    return fine, middle, coarse


def tower_shapes():
    """The landmark, 70 m high: three versions, each a collection of its own."""
    glass, steel = (150, 185, 205), (110, 120, 135)

    def spire(shape, low, half, top):
        corners = [(-half, -half, low), (half, -half, low), (half, half, low), (-half, half, low)]
        for n in range(4):
            shape.face([corners[n], corners[(n + 1) % 4], (0.0, 0.0, top)], steel)

    fine = Shape()
    fine.box((-11.0, -11.0, 0.0), (11.0, 11.0, 8.0), steel)
    fine.box((-8.0, -8.0, 8.0), (8.0, 8.0, 48.0), glass)
    for x in (-8.4, 7.6):
        for y in (-8.4, 7.6):
            fine.box((x, y, 8.0), (x + 0.8, y + 0.8, 50.0), steel)
    for along in (-2.7, 2.7):
        fine.box((along - 0.2, -8.3, 8.0), (along + 0.2, -8.0, 48.0), steel)
        fine.box((along - 0.2, 8.0, 8.0), (along + 0.2, 8.3, 48.0), steel)
        fine.box((-8.3, along - 0.2, 8.0), (-8.0, along + 0.2, 48.0), steel)
        fine.box((8.0, along - 0.2, 8.0), (8.3, along + 0.2, 48.0), steel)
    for up in (16.0, 24.0, 32.0, 40.0):
        fine.box((-8.35, -8.35, up), (8.35, 8.35, up + 0.4), steel)
    fine.box((-9.0, -9.0, 48.0), (9.0, 9.0, 51.0), steel)
    fine.box((-5.0, -5.0, 51.0), (5.0, 5.0, 62.0), glass)
    spire(fine, 62.0, 5.0, 68.0)
    fine.box((-0.2, -0.2, 67.0), (0.2, 0.2, 72.0), steel)
    middle = Shape()
    middle.box((-11.0, -11.0, 0.0), (11.0, 11.0, 8.0), steel)
    middle.box((-8.0, -8.0, 8.0), (8.0, 8.0, 48.0), glass)
    middle.box((-9.0, -9.0, 48.0), (9.0, 9.0, 51.0), steel)
    middle.box((-5.0, -5.0, 51.0), (5.0, 5.0, 62.0), glass)
    spire(middle, 62.0, 5.0, 68.0)
    coarse = Shape()
    coarse.box((-8.5, -8.5, 0.0), (8.5, 8.5, 51.0), glass)
    spire(coarse, 51.0, 5.0, 68.0)
    return fine, middle, coarse


def rotunda_shape():
    """The round hall: a drum of 9 m with a dome, 48 sides. Smooth, so the converter
    can make its coarser versions."""
    around, radius = 48, 9.0
    rings = [(radius, up) for up in (0.0, 1.5, 3.0, 4.5, 6.0, 7.5, 9.0)]
    for n in range(1, 10):
        angle = math.pi / 2 * n / 10
        rings.append((radius * math.cos(angle), 9.0 + 6.0 * math.sin(angle)))
    shape = Shape()

    def point(ring, n):
        angle = 2 * math.pi * n / around
        return (rings[ring][0] * math.cos(angle), rings[ring][0] * math.sin(angle), rings[ring][1])

    for ring in range(len(rings) - 1):
        for n in range(around):
            rgb = (214, 200, 170) if ring < 6 else (120, 150, 140)
            shape.face([point(ring, n), point(ring, n + 1), point(ring + 1, n + 1), point(ring + 1, n)], rgb)
    last = len(rings) - 1
    for n in range(around):
        shape.face([point(last, n), point(last, n + 1), (0.0, 0.0, 15.0)], (120, 150, 140))
    return shape


def car_shape():
    """4 m long, its nose along Blender's +y (the game's -z, the way every model faces)."""
    body, dark, glass_ = (255, 255, 255), (40, 40, 45), (90, 110, 130)
    shape = Shape()
    shape.box((-0.85, -2.0, 0.35), (0.85, 2.0, 1.0), body, bottom=True)
    shape.box((-0.75, -1.3, 1.0), (0.75, 0.7, 1.5), glass_)
    for x in (-0.95, 0.7):
        for y in (-1.5, 0.9):
            shape.box((x, y, 0.0), (x + 0.25, y + 0.6, 0.6), dark, bottom=True)
    shape.box((-0.6, 1.9, 0.6), (0.6, 2.05, 0.8), (250, 240, 200))  # the lights, at the nose
    return shape


def bin_shape():
    shape, around, radius = Shape(), 8, 0.3
    rim = lambda r, up, n: (r * math.cos(2 * math.pi * n / around), r * math.sin(2 * math.pi * n / around), up)
    for n in range(around):
        shape.face([rim(radius, 0.0, n), rim(radius, 0.0, n + 1), rim(radius, 0.85, n + 1), rim(radius, 0.85, n)])
        shape.face([rim(radius, 0.85, n), rim(radius, 0.85, n + 1), rim(radius * 0.5, 0.95, n + 1), rim(radius * 0.5, 0.95, n)], (70, 70, 70))
    shape.face([rim(radius * 0.5, 0.95, n) for n in range(around)], (20, 20, 20))
    return shape


def lamp_shape():
    post, head = (70, 72, 80), (255, 240, 190)
    shape = Shape()
    shape.box((-0.08, -0.08, 0.0), (0.08, 0.08, 4.5), post)
    shape.box((-0.06, -0.06, 4.5), (0.06, 0.9, 4.62), post)
    shape.box((-0.2, 0.5, 4.3), (0.2, 1.0, 4.5), head, bottom=True)
    return shape


# -- The props ----------------------------------------------------------------------------
def props(painted):
    made = {}
    facade = facade_material()
    block = made["Block"] = collection("PROP_Block")
    fine, middle, coarse = block_shapes()
    root = fine.make("Block", block, facade, textured=True)
    put(root, Kind="Building", DrawDistance=0.0)
    for number, (shape, distance) in enumerate(((middle, LOD_NEAR), (coarse, LOD_FAR)), 1):
        version = shape.make(f"Block_LOD{number}", block, facade, textured=True)
        put(version, LodDistance=distance)

    for suffix, label, shape in zip(("", "_LOD1", "_LOD2"), ("Tower", "TowerMiddle", "TowerFar"), tower_shapes()):
        home = made["Tower" + suffix] = collection("PROP_Tower" + suffix)
        root = shape.make(label, home, painted)
        # Every version is a file of its own with a root of its own: each says it is a
        # building and is always drawn, and which level of detail it is.
        put(root, Kind="Building", DrawDistance=0.0, Detail=("", "_LOD1", "_LOD2").index(suffix))

    rotunda = made["Rotunda"] = collection("PROP_Rotunda")
    root = rotunda_shape().make("Rotunda", rotunda, painted, smooth=True)
    bpy.context.view_layer.objects.active = root
    root.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=0.001)
    bpy.ops.object.mode_set(mode="OBJECT")
    root.select_set(False)
    # One model; the converter cuts it down to 600 triangles and makes two coarser
    # versions, shown from the same distances as a block's.
    put(root, Kind="Building", DrawDistance=0.0, LodTopTriangles=600, LodLevels=2, LodTriangles=[0.25, 0.06], LodDistances=[LOD_NEAR, LOD_FAR])

    car = made["Car"] = collection("PROP_Car")
    put(car_shape().make("Car", car, painted), Kind="Car", DrawDistance=CAR_DRAW, Speed=9.0)
    bin_ = made["Bin"] = collection("PROP_Bin")
    put(bin_shape().make("Bin", bin_, painted), Kind="Bin", DrawDistance=BIN_DRAW)
    lamp = made["Lamp"] = collection("PROP_Lamp")
    put(lamp_shape().make("Lamp", lamp, painted), Kind="Lamp", DrawDistance=LAMP_DRAW)
    return made


def walker(painted):
    """The figure of the pedestrians and the player: one mesh on three bones (the hips
    and two legs), looking along Blender's +y, with two animations as NLA tracks."""
    home = collection("CH_Walker")
    shirt, skin, trousers = (255, 255, 255), (250, 220, 180), (60, 60, 80)
    hip = 0.8
    parts = [  # (low, high, colour, bone)
        ((-0.28, -0.16, hip), (0.28, 0.16, 1.45), shirt, "Hips"),
        ((-0.17, -0.17, 1.45), (0.17, 0.17, 1.8), skin, "Hips"),
        ((-0.05, 0.17, 1.58), (0.05, 0.27, 1.66), (200, 90, 70), "Hips"),
        ((-0.25, -0.1, 0.0), (-0.05, 0.1, hip), trousers, "Leg.L"),
        ((0.05, -0.1, 0.0), (0.25, 0.1, hip), trousers, "Leg.R"),
    ]
    shape, owners = Shape(), []
    for low, high, rgb, bone in parts:
        before = len(shape.points)
        shape.box(low, high, rgb, bottom=True)
        owners += [bone] * (len(shape.points) - before)
    body = shape.make("Walker", home, painted)
    for bone in ("Hips", "Leg.L", "Leg.R"):
        group = body.vertex_groups.new(name=bone)
        group.add([n for n, owner in enumerate(owners) if owner == bone], 1.0, "REPLACE")

    data = bpy.data.armatures.new("Bones")
    bones = bpy.data.objects.new("Bones", data)
    home.objects.link(bones)
    bpy.context.view_layer.objects.active = bones
    bpy.ops.object.mode_set(mode="EDIT")
    hips = data.edit_bones.new("Hips")
    hips.head, hips.tail = (0.0, 0.0, hip), (0.0, 0.0, hip + 0.4)
    for name, x in (("Leg.L", -0.15), ("Leg.R", 0.15)):
        leg = data.edit_bones.new(name)
        leg.head, leg.tail, leg.parent = (x, 0.0, hip), (x, 0.0, hip - 0.4), hips
    bpy.ops.object.mode_set(mode="OBJECT")
    body.parent = bones
    body.modifiers.new("Armature", "ARMATURE").object = bones

    def animation(name, frames, turns):
        """Keys `turns` (bone → one angle a frame, about the bone's own x for a leg
        and its own y, the upright, for the hips) and pushes them down to a track."""
        bones.animation_data_create()
        action = bpy.data.actions.new(name)
        bones.animation_data.action = action
        for bone, angles in turns.items():
            pose = bones.pose.bones[bone]
            pose.rotation_mode = "XYZ"
            for frame, angle in zip(frames, angles):
                pose.rotation_euler = (0.0, angle, 0.0) if bone == "Hips" else (angle, 0.0, 0.0)
                pose.keyframe_insert("rotation_euler", frame=frame)
            pose.rotation_euler = (0.0, 0.0, 0.0)
        bones.animation_data.action = None
        track = bones.animation_data.nla_tracks.new()
        track.name = name
        track.strips.new(name, int(frames[0]), action)

    swing = [0.0, 0.6, 0.0, -0.6, 0.0]
    animation("Walk", [1, 7, 13, 19, 25], {"Leg.L": swing, "Leg.R": [-a for a in swing]})
    animation("Idle", [1, 13, 25, 37, 49], {"Hips": [0.0, 0.25, 0.0, -0.25, 0.0]})
    return home


# -- The tiles ----------------------------------------------------------------------------
def street(u, v):
    """What a place of a tile is, by how far it is from the nearest street's middle:
    road, pavement, or the inside of a block."""
    across = min(min(abs(u - line) for line in LINES), min(abs(v - line) for line in LINES))
    both = max(min(abs(u - line) for line in LINES), min(abs(v - line) for line in LINES))
    if across < 4.0:
        return "crossing" if both < 4.0 else "road"
    return "pavement" if across < 8.0 else "block"


def ground_lines():
    """Where the ground is cut along one axis of a tile: every 4 m across a street
    (road and pavements), every 8 m inside a block."""
    cuts, here = [-TILE / 2], -TILE / 2
    while here < TILE / 2:
        near = min(abs(here + 2.0 - line) for line in LINES) < 8.0
        here += 4.0 if near else 8.0
        cuts.append(here)
    return cuts


def ground_shape(tile, square_here):
    middle = (tile[0] * TILE, tile[1] * TILE)
    shape = Shape()
    cuts = ground_lines()
    for row, (v, v1) in enumerate(zip(cuts, cuts[1:])):
        for column, (u, u1) in enumerate(zip(cuts, cuts[1:])):
            what = street((u + u1) / 2, (v + v1) / 2)
            patch = (column + row) % 2
            if what == "road":
                rgb = (74, 76, 82) if patch else (68, 70, 76)
            elif what == "crossing":
                rgb = (92, 94, 98)
            elif what == "pavement":
                rgb = (168, 166, 160) if patch else (158, 156, 150)
            else:
                x, z = middle[0] + u, middle[1] + v
                paved = square_here and abs(x - SQUARE[0]) < 24 and abs(z - SQUARE[1]) < 24
                rgb = ((196, 180, 150) if patch else (186, 170, 142)) if paved else ((92, 132, 84) if patch else (86, 124, 80))
            x0, x1, z0, z1 = middle[0] + u, middle[0] + u1, middle[1] + v, middle[1] + v1
            shape.face([at(x0, z1), at(x1, z1), at(x1, z0), at(x0, z0)], rgb)
    return shape


def tiles(props_, painted):
    made, bins, cars, crowds, lamps, buildings = [], 0, 0, 0, 0, 0
    for tile in TILES:
        name = f"City_{tile[0]}x{tile[1]}"
        level, walls = collection("LVL_" + name), collection("COL_" + name)
        middle = (tile[0] * TILE, tile[1] * TILE)
        square_here = abs(SQUARE[0] - middle[0]) < 64 and abs(SQUARE[1] - middle[1]) < 64
        # The ground, three times: each cut by the converter into pieces of its size.
        shape = ground_shape(tile, square_here)
        for cell in (64, 32, 16):
            ground = shape.make(f"Ground{cell}.{tile[0]}x{tile[1]}", level, painted)
            put(ground, Kind="Ground", Pieces=cell, DrawCell=cell)
        floor = Shape()
        floor.face([at(middle[0] - 64, middle[1] + 64), at(middle[0] + 64, middle[1] + 64), at(middle[0] + 64, middle[1] - 64), at(middle[0] - 64, middle[1] - 64)])
        floor.make(f"Floor.{tile[0]}x{tile[1]}", walls, painted)

        def solid(x, z, half_x, half_z, high):
            """A box of the collision: what a building is to walk into."""
            box = Shape()
            box.box((x - half_x, -z - half_z, 0.0), (x + half_x, -z + half_z, high), bottom=True)
            box.make(f"Wall.{tile[0]}x{tile[1]}", walls, painted)

        for block in BLOCKS:
            x, z = middle[0] + block[0], middle[1] + block[1]
            if (x, z) == SQUARE:
                hall = copy_of(props_["Rotunda"], "Rotunda", level, at(x, z))
                put(hall, SpawnRadius=BUILDING_SPAWN)
                solid(x, z, 8.0, 8.0, 9.0)
                # The square's bins: three as the prop says, and one that sets its own
                # distances, seen and there from much farther away.
                for n, (dx, dz) in enumerate(((-20.0, -21.0), (20.0, 20.0), (-20.0, 20.0))):
                    put(copy_of(props_["Bin"], f"Bin.Plain.{n + 1}", level, at(x + dx, z + dz)), SpawnRadius=BIN_SPAWN)
                own = copy_of(props_["Bin"], "Bin.Square", level, at(x - 16.0, z - 21.0))
                put(own, SpawnRadius=SQUARE_BIN_SPAWN, DrawDistance=SQUARE_BIN_DRAW, Paint=colour(220, 120, 40))
                crowd = empty("Crowd.Square", level, at(x - 6.0, z - 18.0), "CIRCLE", 5.0)
                put(crowd, Spawner="Pedestrian", SpawnCount=3, SpawnEvery=0.4, SpawnScatter=5.0, Stroll=14.0, SpawnRadius=CROWD_SPAWN)
                crowds += 1
                continue
            if (x, z) in TOWERS:
                tower = copy_of(props_["Tower"], "Tower", level, at(x, z))
                put(tower, SpawnRadius=BUILDING_SPAWN, PropLodDistances=TOWERS[(x, z)])
                solid(x, z, 11.0, 11.0, 12.0)
                buildings += 1
                continue
            # Four lots, most with an office block: each a copy of the one prop, with
            # its own size and paint.
            for lot_x in (-12.0, 12.0):
                for lot_z in (-12.0, 12.0):
                    if rng.random() < 0.15:
                        continue
                    wide, deep, high = rng.uniform(0.8, 1.2), rng.uniform(0.8, 1.2), rng.choice((0.8, 1.0, 1.0, 1.4, 1.8, 2.4))
                    office = copy_of(props_["Block"], "Block", level, at(x + lot_x, z + lot_z), (wide, deep, high))
                    put(office, SpawnRadius=BUILDING_SPAWN, Paint=colour(*rng.choice(PAINTS)))
                    solid(x + lot_x, z + lot_z, 8.3 * wide, 8.3 * deep, 6.0)
                    buildings += 1
            # A bin at two corners of the block, on the pavement.
            for dx, dz in ((-26.0, -26.0), (26.0, 26.0)):
                put(copy_of(props_["Bin"], "Bin", level, at(x + dx, z + dz)), SpawnRadius=BIN_SPAWN)
                bins += 1
        # A car round two of the tile's blocks: its marker in the block's middle, where
        # the rectangle it drives round is centred.
        for n, block in enumerate((BLOCKS[0], BLOCKS[3])):
            x, z = middle[0] + block[0], middle[1] + block[1]
            car = copy_of(props_["Car"], "Car", level, at(x, z))
            put(car, SpawnRadius=CAR_SPAWN, Round=[60.0, 60.0], Ahead=float(rng.randrange(0, 240, 20)), Speed=rng.choice((8.0, 9.0, 11.0)), Paint=colour(*rng.choice(CAR_PAINTS)))
            if (x, z) == WATCHED_CAR:
                # The car the example's tour overtakes and then waits for: it starts
                # where it will be driving up the long street at the right time.
                car.name = "Car.Watched"
                put(car, Ahead=WATCHED_CAR_AHEAD, Speed=9.0, Paint=colour(230, 200, 40))
            cars += 1
        # A lamp at each crossing, and one crowd on the pavement of every tile.
        for u in LINES[:2]:
            for v in LINES[:2]:
                copy_of(props_["Lamp"], "Lamp", level, at(middle[0] + u + 6.0, middle[1] + v + 6.0), turn=math.pi / 4)
                lamps += 1
        if not square_here:
            crowd = empty("Crowd", level, at(middle[0] + 20.0, middle[1] + 6.0), "CIRCLE", 5.0)
            put(crowd, Spawner="Pedestrian", SpawnCount=3, SpawnEvery=0.4, SpawnScatter=4.0, Stroll=10.0, SpawnRadius=CROWD_SPAWN)
            crowds += 1
        made.append((name, level, walls, middle))
    # The bin the example's checks watch: by itself on the south pavement of the long
    # street, 48 m east of where the player starts.
    watched = copy_of(props_["Bin"], "Bin.Watched", made[0][1], at(48.0, 7.0))
    put(watched, SpawnRadius=BIN_SPAWN)
    print(f"make-city: {buildings} buildings, {bins + 5} bins, {cars} cars, {lamps} lamps, {crowds} crowds in {len(made)} tiles")
    return made


# -- The export ---------------------------------------------------------------------------
def export(made_tiles, assets):
    core.stamp_instances()
    options = dict(core.table().content.get("export") or {"export_format": "GLB", "export_extras": True})
    middles = {"LVL_" + name: middle for name, _, _, middle in made_tiles}
    middles.update({"COL_" + name: middle for name, _, _, middle in made_tiles})
    written = 0
    for home in bpy.data.collections:
        _, folder = core.role_of(home.name)
        if folder is None:
            continue
        # A tile is exported round its own middle: moved there, and back. Blender
        # writes a whole copy of a prop under each of its instances, which the converter
        # then leaves out again (docs/workflow/copies-and-rules.md); with 20 buildings a
        # tile that is most of the file, so here the markers are exported as the plain
        # empties the converter makes of them anyway.
        shift = middles.get(home.name)
        tops = [thing for thing in home.objects if thing.parent is None] if shift else []
        copies = [thing for thing in tops if thing.instance_type == "COLLECTION"]
        for thing in tops:
            thing.location.x -= shift[0]
            thing.location.y += shift[1]
        for thing in copies:
            thing.instance_type = "NONE"
        bpy.context.view_layer.update()
        os.makedirs(os.path.join(assets, folder), exist_ok=True)
        bpy.ops.export_scene.gltf(filepath=os.path.join(assets, folder, home.name + ".glb"), collection=home.name, use_active_collection=False, **options)
        for thing in tops:
            thing.location.x += shift[0]
            thing.location.y -= shift[1]
        for thing in copies:
            thing.instance_type = "COLLECTION"
        written += 1
    bpy.context.view_layer.update()
    print(f"make-city: {written} files exported to assets/")


def main():
    for thing in list(bpy.data.objects):
        bpy.data.objects.remove(thing)
    for old in list(bpy.data.collections):
        bpy.data.collections.remove(old)
    bevy_ps2_props.register()
    # A game folder of its own, so that the .blend remembers no folder of this computer:
    # the list of properties (made by `./x props city`), and the file saved beside it.
    game = os.path.join(WORK, "city")
    os.makedirs(os.path.join(game, "art"))
    os.makedirs(os.path.join(game, "assets"))
    shutil.copy(os.path.join(HERE, "Cargo.toml"), game)
    shutil.copy(os.path.join(HERE, "assets", "properties.json"), os.path.join(game, "assets"))
    blend = os.path.join(game, "art", "City.blend")
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    core.reload()
    if "Building" not in core.table().kinds:
        raise SystemExit("make-city: the list has no kind Building: run ./x props city first")

    painted = painted_material()
    props_ = props(painted)
    walker(painted)
    made_tiles = tiles(props_, painted)
    # The props and the figure stand at the origin, inside the city: out of the view.
    layers = bpy.context.view_layer.layer_collection.children
    for layer in layers:
        if layer.name.startswith(("PROP_", "CH_", "COL_")):
            layer.hide_viewport = True
    export(made_tiles, os.path.join(game, "assets"))
    findings = core.check_scene()
    for finding in findings:
        print("make-city: check scene:", finding.level, finding.thing, finding.message)
    print(f"make-city: check scene: {len(findings)} to look at")
    bpy.ops.wm.save_mainfile()
    print("make-city: saved", os.path.relpath(blend, WORK))


main()
