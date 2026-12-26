"""Takes the screenshots of Blender that docs/BLENDER.md shows. Run by tools/doc-shots/run.sh.

    blender --window-geometry 0 0 1280 800 --python blender_shots.py -- <out-folder>

(with an empty settings folder, so that no splash screen and no list of recent files is
shown: run.sh sees to it.)

It builds a small scene in memory (nothing is opened and nothing is saved), shows one
editor at a time in the window's largest area, and writes a picture of that area only
(`screen.screenshot_area`), so no title bar and no file path is in a picture. Then it
closes Blender. The pictures are raw: tools/doc-shots/crop.py cuts and shrinks them.

Written for Blender 5.1. A window is needed: `screenshot_area` does not work with `-b`.
"""
import os
import sys

import bpy

OUT = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "."


def collection(name, parent=None):
    made = bpy.data.collections.new(name)
    (parent or bpy.context.scene.collection).children.link(made)
    return made


def box(name, into, at=(0, 0, 0), size=(1, 1, 1), properties=None):
    bpy.ops.mesh.primitive_cube_add(location=at)
    thing = bpy.context.active_object
    thing.name, thing.scale = name, size
    place(thing, into, properties)
    return thing


def empty(name, into, at=(0, 0, 0), kind="PLAIN_AXES", properties=None):
    thing = bpy.data.objects.new(name, None)
    thing.empty_display_type, thing.location = kind, at
    bpy.context.scene.collection.objects.link(thing)
    place(thing, into, properties)
    return thing


def place(thing, into, properties):
    for other in list(thing.users_collection):
        other.objects.unlink(thing)
    into.objects.link(thing)
    for key, value in (properties or {}).items():
        thing[key] = value


def track(thing, name, frames):
    """One NLA track called `name` on the object, from a small action made here."""
    for frame, height in frames:
        thing.location.z = height
        thing.keyframe_insert("location", frame=frame)
    data = thing.animation_data
    action = data.action
    action.name = f"{thing.name}.{name}"
    data.action = None
    made = data.nla_tracks.new()
    made.name = name
    made.strips.new(name, 1, action)


def build():
    for thing in list(bpy.data.objects):
        bpy.data.objects.remove(thing)
    for old in list(bpy.data.collections):
        bpy.data.collections.remove(old)
    level, walls = collection("LVL_Yard"), collection("COL_Yard")
    lantern, walker, notes = collection("PROP_Lantern"), collection("CH_Walker"), collection("DEV_Notes")
    box("Ground", level, (0, 0, -0.1), (8, 8, 0.1))
    box("Rock", level, (3, 2, 0.5), (0.8, 0.8, 0.5))
    box("Rock_LOD1", level, (3, 2, 0.5), (0.8, 0.8, 0.5), {"LodDistance": 12.0})
    box("Rock_LOD2", level, (3, 2, 0.5), (0.8, 0.8, 0.5), {"LodDistance": 24.0})
    box("Sign", level, (-2, 3, 1), (0.4, 0.05, 0.3), {"Rotate": 1.5})
    box("Pond", level, (-3, -3, 0.01), (2, 2, 0.01), {"ScrollU": 0.25, "NoFog": True})
    empty("Start", level, (0, -4, 0), properties={"SpawnPoint": "north gate"})
    empty("LanternPost", level, (2, -2, 0), properties={"PropSpawn": "Lantern"})
    empty("DoorZone", level, (0, 5, 1), "CUBE", {"Trigger": "box", "Layers": 1, "Mask": 1, "Opens": "Door"})
    box("Floor", walls, (0, 0, -0.1), (8, 8, 0.1))
    box("Wall", walls, (0, 6, 1.5), (8, 0.3, 1.5))
    box("Roof", walls, (0, 6, 3.2), (8, 1, 0.1), {"NoGrab": True})
    box("Plank", walls, (4, 0, 2), (1.5, 0.2, 0.02), {"Ledge": True})
    box("Lantern", lantern, (0, 0, 0.3), (0.15, 0.15, 0.3), {"Blend": "add"})
    body = box("Body", walker, (-5, 0, 1.2), (0.3, 0.2, 0.5), {"Event.Walk.Step": [0.25, 0.75]})
    left = box("Leg.L", walker, (-5.15, 0, 0.35), (0.1, 0.1, 0.35))
    right = box("Leg.R", walker, (-4.85, 0, 0.35), (0.1, 0.1, 0.35))
    for part, lift in ((body, 0.05), (left, 0.2), (right, 0.2)):
        rest = part.location.z
        track(part, "Idle", ((1, rest), (24, rest + lift * 0.2), (48, rest)))
        track(part, "Walk", ((1, rest), (12, rest + lift), (24, rest)))
    box("Reference", notes, (8, 8, 1))
    bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children["PROP_Lantern"]
    try:
        bpy.ops.collection.exporter_add(name="IO_FH_gltf2")
        chosen = lantern.exporters[0].export_properties
        chosen.filepath = "//../assets/props/PROP_Lantern.glb"
        chosen.export_format, chosen.export_extras = "GLB", True
        chosen.export_cameras, chosen.export_lights = True, True
        chosen.export_animation_mode = "NLA_TRACKS"
    except Exception as error:  # the picture is taken anyway, and shows what there is
        print("doc-shots: exporter not set up:", error)
    return {"body": body}


def split():
    """Cuts the window's largest area in two: a narrow one for lists and panels, which
    read badly stretched wide, and a wide one for the editors that want room."""
    window = bpy.context.window_manager.windows[0]
    largest = max(window.screen.areas, key=lambda a: a.width * a.height)
    with bpy.context.temp_override(window=window, area=largest):
        bpy.ops.screen.area_split(direction="VERTICAL", factor=0.42)


def window_and_area(which="narrow"):
    """The window and one of the two areas `split` made: they are the two largest.
    (Looked up each time, and only after the window has drawn again: until then the
    new areas do not know their sizes.)"""
    window = bpy.context.window_manager.windows[0]
    two = sorted(window.screen.areas, key=lambda a: a.width * a.height)[-2:]
    narrow, wide = sorted(two, key=lambda a: a.width)
    return window, narrow if which == "narrow" else wide


def select(name):
    for thing in bpy.data.objects:
        thing.select_set(thing.name == name)
    bpy.context.view_layer.objects.active = bpy.data.objects[name]


def show_properties(tab, search, name=None, layer=None):
    def setup():
        _, area = window_and_area()
        area.ui_type = "PROPERTIES"
        if name:
            select(name)
        if layer:
            bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children[layer]
        space = area.spaces.active
        try:
            space.context = tab
        except TypeError as error:
            print("doc-shots: tab", tab, "not there:", error)
        space.search_filter = search
    return setup


def show_outliner():
    window, area = window_and_area()
    area.ui_type = "OUTLINER"
    region = next(r for r in area.regions if r.type == "WINDOW")
    with bpy.context.temp_override(window=window, area=area, region=region):
        for _ in range(3):
            bpy.ops.outliner.show_one_level(open=True)


def show_tracks():
    _, area = window_and_area("wide")
    area.ui_type = "NLA_EDITOR"
    for name in ("Body", "Leg.L", "Leg.R"):
        bpy.data.objects[name].select_set(True)
    bpy.context.view_layer.objects.active = bpy.data.objects["Body"]
    bpy.context.scene.frame_end = 48


def fit_tracks():
    window, area = window_and_area("wide")
    region = next(r for r in area.regions if r.type == "WINDOW")
    with bpy.context.temp_override(window=window, area=area, region=region):
        bpy.ops.nla.view_all()


def show_scene():
    window, area = window_and_area("wide")
    area.ui_type = "VIEW_3D"
    for thing in bpy.data.objects:
        thing.select_set(False)
    region = next(r for r in area.regions if r.type == "WINDOW")
    with bpy.context.temp_override(window=window, area=area, region=region):
        bpy.ops.view3d.view_all()


# What to show, the picture's name (None: only a step, to let the window draw), and
# which of the two areas the picture is of.
STEPS = [
    (show_outliner, "collections"),
    (show_properties("OBJECT", "Custom", "DoorZone"), None),
    (show_properties("OBJECT", "Custom", "DoorZone"), "properties-trigger"),
    (show_properties("OBJECT", "Custom", "Start"), "properties-spawn-point"),
    (show_properties("OBJECT", "Custom", "Rock_LOD1"), "properties-lod"),
    (show_properties("OBJECT", "Custom", "Plank"), "properties-ledge"),
    (show_properties("OBJECT", "Custom", "Roof"), "properties-no-grab"),
    (show_properties("OBJECT", "Custom", "Body"), "properties-event"),
    (show_properties("COLLECTION", "Export", layer="PROP_Lantern"), "exporter"),
    (show_tracks, None, "wide"),
    (fit_tracks, "nla-tracks", "wide"),
    (show_scene, "scene", "wide"),
]
state = {"at": -1, "waited": False, "built": False}


def tick():
    try:
        return step()
    except Exception as error:  # never leave a window open behind a mistake
        print("doc-shots: stopped:", error)
        bpy.ops.wm.quit_blender()
        return None


def step():
    if not state["built"]:
        build()
        split()
        state["built"] = True
        return 1.0
    at, waited = state["at"], state["waited"]
    # Ask for the window to be drawn again: an editor that was only just put in an
    # area is not drawn by itself while nobody touches the mouse.
    for area in bpy.context.window_manager.windows[0].screen.areas:
        area.tag_redraw()
    # A new editor is on the screen one drawing later than it is asked for (seen with
    # Blender 5.1.1 on macOS), so each step waits a turn before its picture is taken.
    if at >= 0 and not waited:
        state["waited"] = True
        return 0.7
    if at >= 0 and STEPS[at][1]:
        window, area = window_and_area(STEPS[at][2] if len(STEPS[at]) > 2 else "narrow")
        with bpy.context.temp_override(window=window, area=area):
            bpy.ops.screen.screenshot_area(filepath=os.path.join(OUT, STEPS[at][1] + ".png"))
    at += 1
    state.update(at=at, waited=False)
    if at == len(STEPS):
        bpy.ops.wm.quit_blender()
        return None
    try:
        STEPS[at][0]()
    except Exception as error:
        print("doc-shots: step", STEPS[at][1], "failed:", error)
    return 0.7


os.makedirs(OUT, exist_ok=True)
bpy.app.timers.register(tick, first_interval=1.5)
