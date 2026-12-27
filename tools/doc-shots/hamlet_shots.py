"""Takes more screenshots of Blender for docs/BLENDER.md and docs/blender-properties.md,
of a real example: examples/scene/art/Hamlet.blend. Run by hamlet-shots.sh (beside this file).

    blender --enable-event-simulate --window-geometry 0 0 1280 800 <copy of Hamlet.blend> \
        --python hamlet_shots.py -- <out-folder> [only-these-shots,...]

Nothing is saved: the file is opened, shown, and Blender is closed. A picture is of one
area of the window (`screen.screenshot_area`) or, for a pop-up, of the window's own
drawing (`screen.screenshot`), so no title bar and no file path of this machine is in a
picture. `--enable-event-simulate` lets the script press Escape and click a panel
header, and makes Blender ignore the real mouse and keyboard meanwhile.

Written for Blender 5.1, as tools/doc-shots/blender_shots.py is, and built the same way:
a timer shows one thing at a time and takes its picture a moment later.
"""
import os
import sys

import bpy

ARGS = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else ["."]
OUT = ARGS[0]
ONLY = set(ARGS[1].split(",")) if len(ARGS) > 1 and ARGS[1] else None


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


def main_region(area):
    return next(r for r in area.regions if r.type == "WINDOW")


def select(*names):
    for thing in bpy.data.objects:
        thing.select_set(thing.name in names)
    bpy.context.view_layer.objects.active = bpy.data.objects[names[0]]


def layer(name):
    bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children[name]


def properties(tab, search="", name=None, collection=None, before=None):
    def setup():
        _, area = window_and_area()
        area.ui_type = "PROPERTIES"
        if before:
            before()
        if name:
            select(name)
        if collection:
            layer(collection)
        space = area.spaces.active
        try:
            space.context = tab
        except TypeError as error:
            print("more-shots: tab", tab, "not there yet:", error)
        space.search_filter = search
    return setup


def outliner(levels=1):
    def setup():
        window, area = window_and_area()
        area.ui_type = "OUTLINER"
        for thing in bpy.data.objects:
            thing.select_set(False)
        with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
            for _ in range(levels):
                bpy.ops.outliner.show_one_level(open=True)
    return setup


def viewport(colour="TEXTURE", names=None, distance=None, turn=None, show_names=False, hide=("COL_Hamlet",)):
    """The 3D viewport. `colour` is what a solid view takes its colours from, or
    "MATERIAL" for the material preview. The collections named in `hide` are not shown:
    the collision collection lies exactly on the level and would cover it."""
    def setup():
        window, area = window_and_area("wide")
        area.ui_type = "VIEW_3D"
        space = area.spaces.active
        for child in bpy.context.view_layer.layer_collection.children:
            child.hide_viewport = child.name in hide
        if colour == "MATERIAL":
            space.shading.type = "MATERIAL"
        else:
            space.shading.type = "SOLID"
            space.shading.color_type = colour
            space.shading.light = "STUDIO"
        space.show_region_ui = False
        space.show_region_toolbar = False
        for thing in bpy.data.objects:
            thing.show_name = show_names and thing.type == "EMPTY"
        if names:
            select(*names)
        else:
            for thing in bpy.data.objects:
                thing.select_set(False)
        with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
            if names:
                bpy.ops.view3d.view_selected()
            else:
                bpy.ops.view3d.view_all()
        view = space.region_3d
        if turn:
            from mathutils import Euler
            view.view_rotation = Euler(turn, "XYZ").to_quaternion()
        if distance:
            view.view_distance = distance
    return setup


def nodes(name, slot=0):
    def setup():
        window, area = window_and_area("wide")
        area.ui_type = "ShaderNodeTree"
        select(name)
        bpy.data.objects[name].active_material_index = slot
        space = area.spaces.active
        space.show_region_ui = False
        space.show_region_toolbar = False
    return setup


def fit_nodes():
    window, area = window_and_area("wide")
    with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
        bpy.ops.node.view_all()


def tracks():
    _, area = window_and_area("wide")
    area.ui_type = "NLA_EDITOR"
    select("Torso", "Arm.L", "Arm.R", "Leg.L", "Leg.R")
    bpy.context.scene.frame_end = 48


def fit_tracks():
    window, area = window_and_area("wide")
    with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
        bpy.ops.nla.view_all()


def add_property():
    """What the button New does: a property called `prop` with the value 1.0."""
    window, area = window_and_area()
    with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
        bpy.ops.wm.properties_add(data_path="object")


def edit_property():
    """What the gear beside a property does: the pop-up 'Edit Property'."""
    window, area = window_and_area()
    region = main_region(area)
    window.event_simulate("MOUSEMOVE", "NOTHING", x=area.x + area.width // 2, y=area.y + area.height * 3 // 4)
    with bpy.context.temp_override(window=window, area=area, region=region):
        bpy.ops.wm.properties_edit("INVOKE_DEFAULT", data_path="object", property_name="prop")


def off_the_buttons():
    """Moves the mouse onto the pop-up's title, where no tool tip appears."""
    window, area = window_and_area()
    window.event_simulate("MOUSEMOVE", "NOTHING", x=area.x + area.width // 2 - 150, y=area.y + area.height * 3 // 4 + 74)


def file_menu():
    """The File menu, opened where the mouse is put: at the top left of the wide area."""
    window, area = window_and_area("wide")
    window.event_simulate("MOUSEMOVE", "NOTHING", x=area.x + 60, y=area.y + area.height - 120)
    with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
        bpy.ops.wm.call_menu(name="TOPBAR_MT_file")


def scroll(amount):
    def setup():
        window, area = window_and_area()
        with bpy.context.temp_override(window=window, area=area, region=main_region(area)):
            bpy.ops.view2d.scroll_down(deltay=amount, page=True)
    return setup


def click_window(x, down):
    """A click in the window, `x` pixels from its left and `down` pixels from its top."""
    def setup():
        window = bpy.context.window_manager.windows[0]
        y = window.height - down
        window.event_simulate("MOUSEMOVE", "NOTHING", x=x, y=y)
        window.event_simulate("LEFTMOUSE", "PRESS", x=x, y=y)
        window.event_simulate("LEFTMOUSE", "RELEASE", x=x, y=y)
    return setup


def move_window(x, down):
    def setup():
        window = bpy.context.window_manager.windows[0]
        window.event_simulate("MOUSEMOVE", "NOTHING", x=x, y=window.height - down)
    return setup


def escape():
    window = bpy.context.window_manager.windows[0]
    window.event_simulate("ESC", "PRESS")
    window.event_simulate("ESC", "RELEASE")


def finish_property():
    """The property as it is after the pop-up: named Rotate, with a speed."""
    thing = bpy.data.objects["Mill"]
    if "prop" in thing:
        del thing["prop"]
    thing["Rotate"] = 1.5


def click(which, across, down):
    """A click in an area: `across` and `down` are shares of its width and height,
    measured from its top left corner."""
    def setup():
        window, area = window_and_area(which)
        x, y = int(area.x + across * area.width), int(area.y + area.height - down * area.height)
        window.event_simulate("MOUSEMOVE", "NOTHING", x=x, y=y)
        window.event_simulate("LEFTMOUSE", "PRESS", x=x, y=y)
        window.event_simulate("LEFTMOUSE", "RELEASE", x=x, y=y)
    return setup


def nothing():
    pass


# (what to show, the picture's name or None for a step without one, which part:
# "narrow", "wide" or "window").
ALL = ("CH_Walker", "COL_Hamlet", "LVL_Hamlet", "PROP_Lantern", "PROP_Flag")
STEPS = [
    (outliner(1), "hamlet-outliner", "narrow"),
    (viewport("MATERIAL", turn=(1.1, 0.0, 0.6)), None, "wide"),
    (nothing, None, "wide"),
    (nothing, None, "wide"),
    (nothing, None, "wide"),
    (nothing, None, "wide"),
    (nothing, "hamlet-level", "wide"),
    (viewport("OBJECT", turn=(1.1, 0.0, 0.6), hide=tuple(n for n in ALL if n != "COL_Hamlet")), None, "wide"),
    (nothing, "hamlet-collision", "wide"),
    (properties("OBJECT", "Custom", "Mill"), None, "narrow"),
    (properties("OBJECT", "Custom", "Mill"), "property-new-1", "narrow"),
    (add_property, "property-new-2", "narrow"),
    (edit_property, None, "window"),
    (off_the_buttons, "property-edit", "window"),
    (escape, None, "narrow"),
    (finish_property, "property-new-3", "narrow"),
    (properties("OBJECT", "Custom", "Hub"), "properties-rotate", "narrow"),
    (properties("OBJECT", "Custom", "Start"), "properties-start", "narrow"),
    (properties("OBJECT", "Custom", "PondEdge"), "properties-pond-edge", "narrow"),
    (properties("OBJECT", "Custom", "Lantern.Pond"), "properties-lantern-pond", "narrow"),
    (viewport("MATERIAL", names=("Lantern.Pond",), distance=9.0, show_names=True), None, "wide"),
    (nothing, "marker-empty", "wide"),
    (properties("COLLECTION", "Export", "Ground", collection="LVL_Hamlet"), None, "narrow"),
    (properties("COLLECTION", "Export", "Ground", collection="LVL_Hamlet"), "exporter-level", "narrow"),
    (scroll(600), "exporter-level-2", "narrow"),
    (scroll(600), "exporter-level-3", "narrow"),
    (scroll(600), "exporter-level-4", "narrow"),
    (scroll(600), "exporter-level-5", "narrow"),
    (properties("MATERIAL", "Render Method", "Pond"), None, "narrow"),
    (properties("MATERIAL", "Render Method", "Pond"), "material-pond", "narrow"),
    (properties("MATERIAL", "Backface", "Fence"), "material-fence", "narrow"),
    (properties("DATA", "Color Attributes", "Ground"), "vertex-colours-panel", "narrow"),
    (viewport("VERTEX", names=("Ground",)), None, "wide"),
    (nothing, "vertex-colours-viewport", "wide"),
    (nodes("Mill"), None, "wide"),
    (fit_nodes, "material-texture", "wide"),
    (nodes("Fence"), None, "wide"),
    (fit_nodes, "material-cutout", "wide"),
    (nodes("Ground"), None, "wide"),
    (fit_nodes, "material-vertex-colours", "wide"),
    (tracks, None, "wide"),
    (fit_tracks, "nla-walker", "wide"),
    (viewport("MATERIAL", turn=(1.1, 0.0, 0.6)), None, "wide"),
    (file_menu, "menu-file", "window"),
    (escape, None, "narrow"),
]
EXTRA = os.environ.get("MORE_SHOTS_STEPS")
if EXTRA:  # trial steps while a picture is being worked out: Python that makes a list
    STEPS = eval(EXTRA)
state = {"at": -1, "waited": False, "built": False}


def tick():
    try:
        return step()
    except Exception as error:  # never leave a window open behind a mistake
        import traceback
        traceback.print_exc()
        print("more-shots: stopped:", error)
        bpy.ops.wm.quit_blender()
        return None


def step():
    if not state["built"]:
        split()
        state["built"] = True
        return 1.0
    at, waited = state["at"], state["waited"]
    window = bpy.context.window_manager.windows[0]
    for area in window.screen.areas:
        area.tag_redraw()
    if at >= 0 and not waited:
        state["waited"] = True
        return 0.8
    if at >= 0 and STEPS[at][1] and (ONLY is None or STEPS[at][1] in ONLY):
        path = os.path.join(OUT, STEPS[at][1] + ".png")
        if STEPS[at][2] == "window":
            with bpy.context.temp_override(window=window):
                bpy.ops.screen.screenshot(filepath=path)
        else:
            _, area = window_and_area(STEPS[at][2])
            with bpy.context.temp_override(window=window, area=area):
                bpy.ops.screen.screenshot_area(filepath=path)
        print("more-shots: took", STEPS[at][1])
    at += 1
    state.update(at=at, waited=False)
    if at == len(STEPS):
        bpy.ops.wm.quit_blender()
        return None
    try:
        STEPS[at][0]()
    except Exception as error:
        print("more-shots: step", at, STEPS[at][1], "failed:", error)
    return 0.8


os.makedirs(OUT, exist_ok=True)
bpy.app.timers.register(tick, first_interval=2.0)
