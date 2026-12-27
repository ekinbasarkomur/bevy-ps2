"""Takes the pictures of Blender that docs/distances.md shows. Run by
tools/doc-shots/run.sh.

    blender --window-geometry 0 0 1280 800 --python city_shots.py -- <out-folder> <work-folder>

It opens the city of examples/city (art/City.blend, which examples/city/make-city.sh
makes) from a copy of the game's folder in `<work-folder>`, so that no folder of this
computer is in a picture. It shows the add-on's panel for one object at a time, and the
3D view with the add-on's rings, and writes a picture of that area only. Then it closes
Blender. tools/doc-shots/crop.py cuts the pictures.

Written for Blender 5.1. A window is needed: `screenshot_area` does not work with `-b`.
"""
import math
import os
import shutil
import sys

import bpy

ARGS = sys.argv[sys.argv.index("--") + 1 :]
OUT, WORK = ARGS[0], ARGS[1]
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.append(os.path.join(ROOT, "tools", "blender"))
import bevy_ps2_props  # noqa: E402
from bevy_ps2_props import core  # noqa: E402


def build():
    bevy_ps2_props.register()
    source, game = os.path.join(ROOT, "examples", "city"), os.path.join(WORK, "city")
    os.makedirs(os.path.join(game, "art"))
    os.makedirs(os.path.join(game, "assets"))
    shutil.copy(os.path.join(source, "Cargo.toml"), game)
    shutil.copy(os.path.join(source, "assets", "properties.json"), os.path.join(game, "assets"))
    shutil.copy(os.path.join(source, "art", "City.blend"), os.path.join(game, "art"))
    bpy.ops.wm.open_mainfile(filepath=os.path.join(game, "art", "City.blend"))
    core.reload()
    # Each tile has its ground three times, in pieces of three sizes: one is enough to look at.
    for thing in bpy.data.objects:
        if thing.name.startswith(("Ground64", "Ground16")):
            thing.hide_set(True)
    bpy.context.window_manager.bevy_ps2_hints = True


def split():
    window = bpy.context.window_manager.windows[0]
    largest = max(window.screen.areas, key=lambda a: a.width * a.height)
    with bpy.context.temp_override(window=window, area=largest):
        bpy.ops.screen.area_split(direction="VERTICAL", factor=0.42)


def window_and_area(which="narrow"):
    window = bpy.context.window_manager.windows[0]
    two = sorted(window.screen.areas, key=lambda a: a.width * a.height)[-2:]
    narrow, wide = sorted(two, key=lambda a: a.width)
    return window, narrow if which == "narrow" else wide


def select(*names):
    for thing in bpy.data.objects:
        thing.select_set(thing.name in names)
    bpy.context.view_layer.objects.active = bpy.data.objects[names[0]]


def only_ours(tab):
    """Leaves only the add-on's panel in a tab of the Properties editor."""
    prefix = {"object": "OBJECT_PT_", "scene": "SCENE_PT_"}[tab]
    for name in dir(bpy.types):
        panel = getattr(bpy.types, name)
        if name.startswith(prefix) or getattr(panel, "bl_context", "") == tab and getattr(panel, "bl_space_type", "") == "PROPERTIES" and not name.startswith("BEVYPS2"):
            try:
                bpy.utils.unregister_class(panel)
            except (RuntimeError, ValueError):
                pass


def panel(name, show=None, hide=None):
    def setup():
        window, area = window_and_area()
        # The mouse pointer out of the way: where it rests, Blender shows a tooltip.
        window.cursor_warp(window.width - 40, 40)
        area.ui_type = "PROPERTIES"
        for prop, hidden in ((show, False), (hide, True)):
            if prop:
                bpy.context.view_layer.layer_collection.children[prop].hide_viewport = hidden
        select(name)
        area.spaces.active.context = "OBJECT"
    return setup


def view(*names, top=True, eye=None, looks_at=None):
    def setup():
        window, area = window_and_area("wide")
        area.ui_type = "VIEW_3D"
        space = area.spaces.active
        space.shading.type, space.shading.color_type = "SOLID", "MATERIAL"
        space.shading.light = "STUDIO"
        space.show_region_ui = space.show_region_toolbar = False
        space.overlay.show_extras = True
        space.overlay.show_floor = space.overlay.show_axis_x = space.overlay.show_axis_y = False
        space.clip_end = 2000.0
        select(*names)
        region = next(r for r in area.regions if r.type == "WINDOW")
        with bpy.context.temp_override(window=window, area=area, region=region):
            if top:
                bpy.ops.view3d.view_axis(type="TOP")
                bpy.ops.view3d.view_selected()
                space.region_3d.view_distance *= 2.6
            else:
                from mathutils import Vector

                view3d = space.region_3d
                view3d.view_perspective = "PERSP"
                space.lens = 28.0
                way = Vector(looks_at) - Vector(eye)
                view3d.view_rotation = way.to_track_quat("-Z", "Y")
                view3d.view_location = Vector(looks_at)
                view3d.view_distance = way.length
                for thing in bpy.data.objects:
                    thing.select_set(False)
    return setup


STEPS = [
    (panel("Bin.Watched"), None),
    (panel("Bin.Watched"), "city-bin-copy"),
    (panel("Bin.Square"), "city-bin-own"),
    (panel("Bin", show="PROP_Bin"), "city-bin-root"),
    (panel("Car.Watched", hide="PROP_Bin"), "city-car-copy"),
    (panel("Car", show="PROP_Car"), "city-car-root"),
    (panel("Block.014", hide="PROP_Car"), "city-block-copy"),
    (panel("Block", show="PROP_Block"), "city-block-root"),
    (panel("Block_LOD1"), "city-block-lod"),
    (panel("Rotunda", show="PROP_Rotunda", hide="PROP_Block"), "city-rotunda-root"),
    (panel("Tower.001", hide="PROP_Rotunda"), "city-tower-copy"),
    (panel("Crowd.Square"), "city-crowd"),
    (view("Bin.Square", "Bin.Plain.1", "Car.Watched", "Crowd.Square"), None, "wide"),
    (view("Bin.Square", "Bin.Plain.1", "Car.Watched", "Crowd.Square"), "city-rings", "wide"),
    # The long street from where the example's player starts, as the game's camera has it
    # (the game's x is Blender's x, its z is Blender's -y).
    (view("Bin.Watched", top=False, eye=(-7.0, -5.0, 3.2), looks_at=(0.0, -5.0, 1.4)), None, "wide"),
    (view("Bin.Watched", top=False, eye=(-7.0, -5.0, 3.2), looks_at=(0.0, -5.0, 1.4)), "city-street", "wide"),
]
state = {"at": -1, "waited": False, "built": False}


def tick():
    try:
        return step()
    except Exception as error:  # never leave a window open behind a mistake
        import traceback

        traceback.print_exc()
        print("doc-shots: stopped:", error)
        bpy.ops.wm.quit_blender()
        return None


def step():
    if not state["built"]:
        build()
        split()
        only_ours("object")
        state["built"] = True
        return 1.5
    at, waited = state["at"], state["waited"]
    for area in bpy.context.window_manager.windows[0].screen.areas:
        area.tag_redraw()
    if at >= 0 and not waited:
        state["waited"] = True
        return 0.7
    if at >= 0 and STEPS[at][1]:
        window, area = window_and_area(STEPS[at][2] if len(STEPS[at]) > 2 else "narrow")
        with bpy.context.temp_override(window=window, area=area):
            bpy.ops.screen.screenshot_area(filepath=os.path.join(OUT, STEPS[at][1] + ".png"))
        print("doc-shots: took", STEPS[at][1])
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
# (Persistent: opening the file would otherwise end the timer.)
bpy.app.timers.register(tick, first_interval=1.5, persistent=True)
