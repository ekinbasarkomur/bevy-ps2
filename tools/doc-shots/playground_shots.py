"""Takes the pictures of the playground (examples/playground) in Blender, with the
add-on's panel, that docs/blender/playground.md shows. Run by tools/doc-shots/run.sh.

    blender --window-geometry 0 0 1280 800 --python playground_shots.py -- <out-folder> <work-folder>

It imports the example's own level and prop, custom properties included, into a game
folder made in `<work-folder>`, so that no folder of this computer is in a picture, and
shows the add-on's panel (tools/blender/bevy_ps2_props, loaded from the repository) for
one object at a time. Then it closes Blender. tools/doc-shots/crop.py cuts the pictures.

Written for Blender 5.1. A window is needed: `screenshot_area` does not work with `-b`.
"""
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

GAME = os.path.join(ROOT, "examples", "playground")


def bring(collection, path):
    """The objects of a .glb, in a collection of this name."""
    home = bpy.data.collections.new(collection)
    bpy.context.scene.collection.children.link(home)
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    for thing in set(bpy.data.objects) - before:
        for other in list(thing.users_collection):
            other.objects.unlink(thing)
        home.objects.link(thing)
        if thing.type == "MESH" and thing.data.materials:
            principled = thing.data.materials[0].node_tree.nodes.get("Principled BSDF")
            thing.color = principled.inputs["Base Color"].default_value
        if thing.type == "EMPTY":
            thing.empty_display_size = 0.35
        if "ColliderMarker" in thing:
            thing.hide_set(True)


def build():
    for thing in list(bpy.data.objects):
        bpy.data.objects.remove(thing)
    for old in list(bpy.data.collections):
        bpy.data.collections.remove(old)
    bevy_ps2_props.register()
    game = os.path.join(WORK, "playground")
    os.makedirs(os.path.join(game, "art"))
    shutil.copytree(os.path.join(GAME, "assets"), os.path.join(game, "assets"))
    shutil.copy(os.path.join(GAME, "Cargo.toml"), game)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(game, "art", "playground.blend"))
    core.reload()
    bring("LVL_Playground", os.path.join(game, "assets", "levels", "LVL_Playground.glb"))
    bring("PROP_Swinger", os.path.join(game, "assets", "props", "PROP_Swinger.glb"))
    bpy.context.view_layer.layer_collection.children["PROP_Swinger"].exclude = True
    bpy.ops.wm.save_mainfile()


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
    for thing in bpy.context.view_layer.objects:
        thing.select_set(thing.name in names)
    bpy.context.view_layer.objects.active = bpy.data.objects[names[0]]


def only_ours():
    """Leaves only the add-on's panel in the Object tab, so that the picture is of it."""
    for name in dir(bpy.types):
        if name.startswith("OBJECT_PT_"):
            try:
                bpy.utils.unregister_class(getattr(bpy.types, name))
            except (RuntimeError, ValueError):
                pass


def panel(name, prop=False):
    def setup():
        window, area = window_and_area()
        window.cursor_warp(window.width - 40, 40)
        area.ui_type = "PROPERTIES"
        bpy.context.view_layer.layer_collection.children["PROP_Swinger"].exclude = not prop
        select(name)
        area.spaces.active.context = "OBJECT"
    return setup


def view(*names):
    def setup():
        window, area = window_and_area("wide")
        area.ui_type = "VIEW_3D"
        space = area.spaces.active
        space.shading.type, space.shading.color_type = "SOLID", "OBJECT"
        space.show_region_ui = space.show_region_toolbar = False
        space.overlay.show_extras = space.overlay.show_floor = True
        bpy.context.view_layer.layer_collection.children["PROP_Swinger"].exclude = True
        select(*names)
        region = next(r for r in area.regions if r.type == "WINDOW")
        with bpy.context.temp_override(window=window, area=area, region=region):
            bpy.ops.view3d.view_axis(type="FRONT")
            bpy.ops.view3d.view_orbit(angle=0.9, type="ORBITUP")
            bpy.ops.view3d.view_selected()
        space.region_3d.view_distance *= 0.55
        select("Hero")
    return setup


STEPS = [
    (panel("Guard"), None),
    (panel("Guard"), "guard"),
    (panel("Hero"), "hero"),
    (panel("RamArea"), "ram-area"),
    (panel("Drone"), "drone"),
    (panel("Camera"), "camera"),
    (panel("Edge", prop=True), "edge"),
    (view("Ground"), None, "wide"),
    (view("Ground"), "view", "wide"),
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
        only_ours()
        state["built"] = True
        return 1.0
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
        # (Expected once: the editor has no tabs yet when it has just been opened.)
        print("doc-shots: step", STEPS[at][1], "failed:", error)
    return 0.7


os.makedirs(OUT, exist_ok=True)
bpy.app.timers.register(tick, first_interval=1.5)
