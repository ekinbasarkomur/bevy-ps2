"""Takes the pictures of the Blender add-on that docs/workflow/ shows. Run by
tools/doc-shots/run.sh.

    blender --window-geometry 0 0 1280 800 --python workflow_shots.py -- <out-folder> <work-folder>

It builds the yard of examples/workflow in Blender, the way a person would with the
add-on (tools/blender/bevy_ps2_props, loaded from the repository), in a game folder made
in `<work-folder>` with a copy of the example's list, so that no folder of this computer
is in a picture. It shows the add-on's panel for one object at a time and writes a
picture of that area only. Then it closes Blender. tools/doc-shots/crop.py cuts the
pictures.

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


def collection(name):
    made = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(made)
    return made


def into(thing, home):
    for other in list(thing.users_collection):
        other.objects.unlink(thing)
    home.objects.link(thing)
    return thing


def box(name, home, at, size, colour=(0.6, 0.6, 0.6), parent=None):
    bpy.ops.mesh.primitive_cube_add(location=at)
    thing = bpy.context.active_object
    thing.name, thing.scale, thing.color = name, size, (*colour, 1.0)
    thing.parent = parent
    return into(thing, home)


def empty(name, home, at, shape="PLAIN_AXES", size=0.5):
    thing = bpy.data.objects.new(name, None)
    thing.location, thing.empty_display_type, thing.empty_display_size = at, shape, size
    home.objects.link(thing)
    return thing


def put(thing, **values):
    """Sets fields the way the panel does: the right form and editor for each type."""
    for name, value in values.items():
        core.write(thing, core.entry_for(thing, name) or {"name": name}, value)


def build():
    for thing in list(bpy.data.objects):
        bpy.data.objects.remove(thing)
    for old in list(bpy.data.collections):
        bpy.data.collections.remove(old)
    bevy_ps2_props.register()
    game = os.path.join(WORK, "workflow")
    os.makedirs(os.path.join(game, "art"))
    shutil.copytree(os.path.join(ROOT, "examples", "workflow", "assets"), os.path.join(game, "assets"), ignore=shutil.ignore_patterns("*.glb"))
    shutil.copy(os.path.join(ROOT, "examples", "workflow", "Cargo.toml"), game)
    # (The door leads to the example's second level, which is not in this .blend.)
    os.makedirs(os.path.join(game, "assets", "levels"), exist_ok=True)
    shutil.copy(os.path.join(ROOT, "examples", "workflow", "assets", "levels", "LVL_Wrong.glb"), os.path.join(game, "assets", "levels"))
    open(os.path.join(game, "assets", "lod.toml"), "w").write("[default]\nLodLevels = 1\n\n[levels]\nLodTopTriangles = 3000\n")
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(game, "art", "yard.blend"))
    core.reload()

    lamp, bot, yard, walls = collection("PROP_Lamp"), collection("CH_Guard"), collection("LVL_Yard"), collection("COL_Yard")
    post = box("Lamp", lamp, (0, 0, 1.0), (0.08, 0.08, 1.0), (0.3, 0.3, 0.35))
    box("Lamp.Head", lamp, (0, 0, 1.2), (2.5, 2.5, 0.2), (1.0, 0.9, 0.6), post)
    put(post, Kind="Lamp", Brightness=2.0)
    body = box("Bot", bot, (0, 0, 0.6), (0.25, 0.2, 0.6), (0.86, 0.27, 0.23))
    box("Bot.Head", bot, (0, 0, 1.3), (0.7, 0.8, 0.3), (0.9, 0.8, 0.7), body)
    for prop in (lamp, bot):
        bpy.context.view_layer.layer_collection.children[prop.name].exclude = True

    ground = box("Ground", yard, (0, 0, -0.1), (9, 7, 0.1), (0.37, 0.55, 0.35))
    bpy.ops.object.select_all(action="DESELECT")
    ground.select_set(True)
    bpy.context.view_layer.objects.active = ground
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.subdivide(number_cuts=20)
    bpy.ops.object.mode_set(mode="OBJECT")
    put(ground, ColliderMarker=True, LodLevels=2, LodDistances=[20.0, 40.0])
    posts = [empty(f"Post.{letter}", yard, at, "SPHERE", 0.2) for letter, at in zip("ABC", ((-6, 4, 0), (-2, 4, 0), (-2, -2, 0)))]
    layer = bpy.context.view_layer
    layer.active_layer_collection = layer.layer_collection.children["LVL_Yard"]
    guard = core.add_kind_object("Guard", (-6, 0, 0))
    put(guard, Speed=3.0, Round="Post.A, Post.B, Post.C", Team=0b101, Mood="alert")
    crate = box("Crate.001", yard, (3, -3, 0.4), (0.4, 0.4, 0.4), (0.63, 0.43, 0.24))
    put(crate, Kind="Crate")
    full = box("Crate.002", yard, (4.2, -3, 0.4), (0.4, 0.4, 0.4), (0.63, 0.43, 0.24))
    lid = box("Crate.002.Lid", yard, (0, 0, 0.44), (1.1, 1.1, 0.1), (0.47, 0.31, 0.16), full)
    put(full, Kind="Crate", Weight=40.0, Contents="coin, key", Points=50, Spill=[0.5, 0.0, 1.0], Lid=lid)
    for name, at in (("Lamp.A", (-4, -4, 0)), ("Lamp.B", (4, 3, 0))):
        copy = core.add_kind_object("Lamp", at)
        copy.name = name
    put(bpy.data.objects["Lamp.B"], Brightness=3.5, Tint=[1.0, 0.5, 0.25])
    own = box("Lamp.C", yard, (6, -5, 0.25), (0.2, 0.2, 0.25), (1, 1, 1))
    put(own, Kind="Lamp", Glow=[0.2, 0.6, 1.0, 0.2])
    door = box("Door", yard, (0, 5, 1.0), (0.6, 0.05, 1.0), (0.5, 0.33, 0.2))
    put(door, Kind="Door", Opens=bpy.data.objects["Lamp.B"], Open=True, Swing=math.radians(60.0), Sign="Keep out\nBy order of the guard", Leads="Wrong")
    nest = empty("Nest", yard, (6, 0, 0), "CIRCLE", 0.6)
    put(nest, Spawner="Guard", SpawnCount=3, SpawnEvery=0.5, SpawnMaxAlive=2, SpawnScatter=2.0, Speed=1.5, Facing=[1.0, 0.0, 0.0])
    start = empty("Start", yard, (0, -5, 0), "ARROWS", 0.5)
    put(start, SpawnPoint="start")
    # The mistakes of the example's second level, here on three more objects.
    ghost = empty("Ghost", yard, (-8, -6, 0), "PLAIN_AXES", 0.3)
    ghost["Kind"] = "Gost"
    typo = box("Lamp.Typo", yard, (-7, -6, 0.25), (0.2, 0.2, 0.25))
    typo["Kind"], typo["Brightnes"], typo["Brightness"] = "Lamp", 3.0, 9.0
    old = box("Crate.Old", yard, (-6, -6, 0.4), (0.4, 0.4, 0.4), (0.63, 0.43, 0.24))
    old["Kind"], old["WalkSpeed"], old["Weight"] = "Crate", 2.0, "heavy"
    box("Floor", walls, (0, 0, -0.1), (9, 7, 0.1))
    layer.layer_collection.children["COL_Yard"].hide_viewport = True
    core.stamp_instances()
    select("Ground")
    bpy.ops.bevy_ps2.preview_levels()
    bpy.ops.bevy_ps2.check_scene()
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
    for thing in bpy.data.objects:
        thing.select_set(thing.name in names)
    bpy.context.view_layer.objects.active = bpy.data.objects[names[0]]


def only_ours(tab):
    """Leaves only the add-on's panel in a tab of the Properties editor, so that the
    picture is of it and not of Blender's own panels above it."""
    prefix = {"object": "OBJECT_PT_", "scene": "SCENE_PT_"}[tab]
    for name in dir(bpy.types):
        panel = getattr(bpy.types, name)
        if name.startswith(prefix) or getattr(panel, "bl_context", "") == tab and getattr(panel, "bl_space_type", "") == "PROPERTIES" and not name.startswith("BEVYPS2"):
            try:
                bpy.utils.unregister_class(panel)
            except (RuntimeError, ValueError):
                pass


def panel(*names, tab="OBJECT", search="", layer=None, show=None, hide=None, tools=False):
    def setup():
        window, area = window_and_area()
        # The mouse pointer out of the way: where it rests, Blender shows a tooltip.
        window.cursor_warp(window.width - 40, 40)
        bpy.context.window_manager.bevy_ps2_role_tools = tools
        area.ui_type = "PROPERTIES"
        for name, out in ((show, False), (hide, True)):
            if name:
                bpy.context.view_layer.layer_collection.children[name].exclude = out
        select(*names)
        if layer:
            bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children[layer]
        area.spaces.active.context = tab
        bpy.context.window_manager.bevy_ps2_search = search
    return setup


def view(*names, top=False):
    def setup():
        window, area = window_and_area("wide")
        area.ui_type = "VIEW_3D"
        space = area.spaces.active
        space.shading.type, space.shading.color_type = "SOLID", "OBJECT"
        space.show_region_ui = space.show_region_toolbar = False
        space.overlay.show_extras = space.overlay.show_floor = True
        select(*names)
        region = next(r for r in area.regions if r.type == "WINDOW")
        with bpy.context.temp_override(window=window, area=area, region=region):
            bpy.ops.view3d.view_axis(type="TOP")
            bpy.ops.view3d.view_selected()
        space.region_3d.view_distance *= 1.5 if not top else 1.1
    return setup


STEPS = [
    (panel("Guard"), None),
    (panel("Guard"), "panel-guard"),
    (panel("Door"), "panel-door"),
    (panel("Lamp.B"), "panel-lamp-copy"),
    (panel("Lamp.A"), "panel-lamp-plain"),
    (panel("Lamp", show="PROP_Lamp"), "panel-lamp-root"),
    (panel("Guard", hide="PROP_Lamp"), None),
    (panel("Crate.002", "Crate.001"), "panel-crates"),
    (panel("Nest"), "panel-spawner"),
    (panel("Crate.002", search="spill"), "panel-vector"),
    (panel("Crate.002", search="lid"), "panel-mesh"),
    (panel("Nest", search="facing"), "panel-direction"),
    (panel("Lamp.C", search="glow"), "panel-color-alpha"),
    (panel("Door", search="leads"), "panel-asset"),
    (panel("Crate.Old"), "panel-wrong"),
    (panel("Lamp.Typo"), "panel-typo"),
    (panel("Ground"), "panel-lod"),
    (panel("Guard", search="spe"), "panel-search"),
    (panel("Crate.001", layer="LVL_Yard", tools=True), "panel-role"),
    (panel("Guard", tab="SCENE"), "panel-game"),
    (view("Guard", "Nest", "Door", "Ground", top=True), None, "wide"),
    (view("Guard", "Nest", "Door", "Ground", top=True), "view-hints", "wide"),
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
        only_ours("scene")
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
        print("doc-shots: step", STEPS[at][1], "failed:", error)
    return 0.7


os.makedirs(OUT, exist_ok=True)
bpy.app.timers.register(tick, first_interval=1.5)
