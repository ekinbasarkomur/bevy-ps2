"""Takes the picture of collections inside collections that docs/workflow/addon-roles.md
shows. Run by tools/doc-shots/run.sh.

    blender --window-geometry 0 0 1280 800 --python nesting_shots.py -- <out-folder>

It builds a small scene in memory (nothing is opened and nothing is saved), shows the
Outliner in a narrow area and writes a picture of that area only, so no title bar and no
file path is in it. Then it closes Blender. tools/doc-shots/crop.py cuts the picture.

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


def box(name, into, at):
    bpy.ops.mesh.primitive_cube_add(location=at)
    thing = bpy.context.active_object
    thing.name = name
    for other in list(thing.users_collection):
        other.objects.unlink(thing)
    into.objects.link(thing)
    return thing


def build():
    # (The file Blender starts with has a cube, a light and a camera: taken away here,
    # not by loading an empty file, which would replace the window this runs in.)
    for thing in list(bpy.data.objects):
        bpy.data.objects.remove(thing)
    for old in list(bpy.data.collections):
        bpy.data.collections.remove(old)
    city = collection("LVL_City")
    box("Road", city, (0, 0, 0))
    # Tidiness: a plain collection inside the level. Its objects are the level's.
    street = collection("Street", city)
    box("Kerb", street, (2, 0, 0))
    box("Sign", street, (4, 0, 0))
    # A prop inside the level: exported twice. The picture shows what not to do.
    box("Bin", collection("PROP_Bin", city), (6, 0, 0))
    box("Ground", collection("COL_City"), (0, 0, -2))
    # Props kept together in a plain collection of their own: in order.
    props = collection("Props")
    box("Lamp", collection("PROP_Lamp", props), (10, 0, 0))
    box("Bench", collection("PROP_Bench", props), (12, 0, 0))
    for thing in bpy.data.objects:
        thing.select_set(False)


def narrow_area():
    window = bpy.context.window_manager.windows[0]
    two = sorted(window.screen.areas, key=lambda a: a.width * a.height)[-2:]
    return window, min(two, key=lambda a: a.width)


def show_outliner():
    window, area = narrow_area()
    area.ui_type = "OUTLINER"
    region = next(r for r in area.regions if r.type == "WINDOW")
    with bpy.context.temp_override(window=window, area=area, region=region):
        for _ in range(4):
            bpy.ops.outliner.show_one_level(open=True)


state = {"at": 0}


def step():
    at = state["at"]
    state["at"] += 1
    if at == 0:
        build()
    window = bpy.context.window_manager.windows[0]
    for area in window.screen.areas:
        area.tag_redraw()
    if at == 0:
        largest = max(window.screen.areas, key=lambda a: a.width * a.height)
        with bpy.context.temp_override(window=window, area=largest):
            bpy.ops.screen.area_split(direction="VERTICAL", factor=0.42)
        return 1.0
    if at == 1:
        show_outliner()
        return 0.7
    if at == 2:  # (an editor is on the screen one drawing after it is asked for)
        return 0.7
    window, area = narrow_area()
    with bpy.context.temp_override(window=window, area=area):
        bpy.ops.screen.screenshot_area(filepath=os.path.join(OUT, "outliner-nesting.png"))
    bpy.ops.wm.quit_blender()
    return None


def tick():
    try:
        return step()
    except Exception as error:  # never leave a window open behind a mistake
        print("doc-shots: stopped:", error)
        bpy.ops.wm.quit_blender()
        return None


bpy.app.timers.register(tick, first_interval=1.5)
