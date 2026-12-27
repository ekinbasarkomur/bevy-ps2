"""The Blender add-on's own test. Run by tools/blender/test-addon.sh:

    blender -b --factory-startup --python tools/blender/test_addon.py -- <zip> <work-folder>

In a Blender without a window it installs the add-on from its zip, makes a small game
folder with a copy of examples/workflow's list, saves a .blend inside it, and then does
what a person would do in the panel, through the same buttons (operators): sets a
kind, gives fields values, picks another object, places a copy of a prop, checks the
scene, fixes what the check finds, exports, converts the export with the converter and
looks for the properties in the .scn. Last, it changes the list file and sees that the
panel's data follows by itself.

Prints `addon-test: PASS` or the list of what failed, and leaves with 0 or 1.
"""
import json, math, os, shutil, struct, subprocess, sys, time

import bpy

ARGS = sys.argv[sys.argv.index("--") + 1 :]
ZIP, WORK = ARGS[0], ARGS[1]
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
failed = []


def check(what, ok):
    print(f"  {'ok  ' if ok else 'FAIL'}  {what}")
    if not ok:
        failed.append(what)


def select(*things):
    for other in bpy.context.selected_objects:
        other.select_set(False)
    for thing in things:
        thing.select_set(True)
    bpy.context.view_layer.objects.active = things[0]


def collection(name):
    made = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(made)
    return made


def box(name, into, at=(0.0, 0.0, 0.0), parent=None):
    bpy.ops.mesh.primitive_cube_add(location=at)
    thing = bpy.context.active_object
    thing.name = name
    for other in list(thing.users_collection):
        other.objects.unlink(thing)
    into.objects.link(thing)
    thing.parent = parent
    return thing


def empty(name, into, at=(0.0, 0.0, 0.0)):
    thing = bpy.data.objects.new(name, None)
    thing.location = at
    into.objects.link(thing)
    return thing


def main():
    # -- Install, as a person would: from the zip. ------------------------------------
    bpy.ops.preferences.addon_install(filepath=ZIP, overwrite=True)
    bpy.ops.preferences.addon_enable(module="bevy_ps2_props")
    import bevy_ps2_props
    from bevy_ps2_props import core, ui

    check("the add-on installs from its zip and is enabled", "bevy_ps2_props" in bpy.context.preferences.addons)
    check("the zip carries its own copies of the shared tools", os.path.dirname(core.shared("props.py")) == os.path.dirname(bevy_ps2_props.__file__))
    check("both panels and the Add menu are registered", all(hasattr(bpy.types, name) for name in ("BEVYPS2_PT_object_view", "BEVYPS2_PT_object_properties", "BEVYPS2_PT_game_view", "BEVYPS2_PT_game_properties", "BEVYPS2_MT_kinds")))
    core.reload()
    check("without a game's list it knows the engine's own properties", core.State.path == "" and "SpawnPoint" in core.table().properties and not core.table().kinds)

    # -- A game folder, and a .blend saved inside it. --------------------------------
    game = os.path.join(WORK, "game")
    os.makedirs(os.path.join(game, "assets"))
    os.makedirs(os.path.join(game, "art"))
    open(os.path.join(game, "Cargo.toml"), "w").write('[package]\nname = "game"\n')
    listed = os.path.join(game, "assets", "properties.json")
    shutil.copy(os.path.join(ROOT, "examples", "workflow", "assets", "properties.json"), listed)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.preferences.addon_enable(module="bevy_ps2_props")
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(game, "art", "yard.blend"))
    core.reload()
    known = core.table()
    check("the list is found by walking up from the .blend", os.path.samefile(core.State.path, listed) and bpy.context.scene.bevy_ps2_list == "")
    check("it has the game's kinds and their fields", sorted(known.kinds) == ["Crate", "Door", "Guard", "Lamp"] and known.entry("Brightness", "Lamp")["max"] == 4)
    check("the assets folder is found too", os.path.samefile(core.assets_folder(bpy.context.scene), os.path.join(game, "assets")))

    # -- The scene: a prop, a level, objects. ------------------------------------------
    lamp = collection("PROP_Lamp")
    root = box("Lamp", lamp)
    box("Lamp.Head", lamp, (0.0, 0.0, 2.0), root)
    yard = collection("lvl_Yard")
    ground = box("Ground", yard)
    guard = empty("Guard", yard, (2.0, 0.0, 0.0))
    posts = [empty(f"Post.{letter}", yard, (index * 2.0, 4.0, 0.0)) for index, letter in enumerate("AB")]
    crates = [box(f"Crate.{n}", yard, (n * 2.0, -4.0, 0.0)) for n in (1, 2, 3)]
    door = box("Door", yard, (-4.0, 0.0, 0.0))

    # Roles.
    check("a prefix in small letters gives no role", core.role_of("lvl_Yard") == (None, None))
    wrong_prefix = [f for f in core.check_scene() if f.thing == "lvl_Yard"]
    check("the check says so", len(wrong_prefix) == 1 and "capitals" in wrong_prefix[0].message)
    layer = bpy.context.view_layer
    layer.active_layer_collection = layer.layer_collection.children["lvl_Yard"]
    bpy.ops.bevy_ps2.set_role(prefix="LVL_")
    check("Make it a level renames the collection", yard.name == "LVL_lvl_Yard")
    yard.name = "LVL_Yard"
    check("an object's role comes from its collection", core.role_of(core.home_collection(ground).name) == ("level", "levels") and core.prop_root(lamp) == root)

    # -- A kind, and typed fields, through the panel's buttons. -----------------------
    select(root)
    bpy.ops.bevy_ps2.pick(name="Kind", value="Lamp")
    check("choosing a kind writes the plain custom property Kind", root["Kind"] == "Lamp" and list(root.keys()) == ["Kind"])
    entry = core.entry_for(root, "Brightness")
    check("a field that is not set shows the kind's default and says so", core.source_of(root, entry) == (1, "the default of Lamp"))
    bpy.ops.bevy_ps2.set_field(name="Brightness")
    check("giving it a value of its own starts from the default", root["Brightness"] == 1.0)
    settings = root.id_properties_ui("Brightness").as_dict()
    check("Blender's own editor has the range and the tooltip from Rust", settings["min"] == 0.0 and settings["max"] == 4.0 and settings["description"] == entry["about"])
    root["Brightness"] = 2.0

    select(guard)
    bpy.ops.bevy_ps2.pick(name="Kind", value="Guard")
    bpy.ops.bevy_ps2.set_field(name="Speed")
    guard["Speed"] = 3.0
    for post in posts:
        bpy.ops.bevy_ps2.pick(name="Round", value=post.name)
    check("a list of objects is kept as their names with commas", guard["Round"] == "Post.A, Post.B")
    bpy.ops.bevy_ps2.pick(name="Round", clear=True)
    check("the last can be taken off the list", guard["Round"] == "Post.A")
    bpy.ops.bevy_ps2.pick(name="Round", value="Post.B")
    bpy.ops.bevy_ps2.pick(name="Mood", value="alert")
    check("a choice is kept as its name", guard["Mood"] == "alert")
    bpy.ops.bevy_ps2.toggle_flag(name="Team", bit=2)
    check("flags are kept as one whole number of bits", guard["Team"] == 0b101 and isinstance(guard["Team"], int))
    check("and shown by their names", core.shown(core.entry_for(guard, "Team"), guard["Team"]) == "red, green")
    bpy.ops.bevy_ps2.set_field(name="Reach")
    check("a length has Blender's distance unit", guard.id_properties_ui("Reach").as_dict()["subtype"] == "DISTANCE")

    select(door)
    bpy.ops.bevy_ps2.pick(name="Kind", value="Door")
    bpy.ops.bevy_ps2.set_field(name="Swing")
    check("an angle is kept in radians and edited in degrees", abs(door["Swing"] - math.radians(90.0)) < 1e-6 and door.id_properties_ui("Swing").as_dict()["subtype"] == "ANGLE")
    door["Swing"] = math.radians(60.0)
    bpy.ops.bevy_ps2.set_field(name="Open")
    check("a switch is a checkbox", door["Open"] is False)
    door["Open"] = True
    bpy.ops.bevy_ps2.set_field(name="Sign")
    door["Sign"] = "Keep out\nBy order"

    # Several objects at once.
    select(*crates)
    bpy.ops.bevy_ps2.pick(name="Kind", value="Crate")
    check("a kind chosen with several selected goes on all", all(crate["Kind"] == "Crate" for crate in crates))
    bpy.ops.bevy_ps2.set_field(name="Weight")
    crates[0]["Weight"] = 40.0
    bpy.ops.bevy_ps2.copy_field(name="Weight")
    check("Copy to selected gives all the active object's value", [crate["Weight"] for crate in crates] == [40.0] * 3)
    select(crates[2])
    bpy.ops.bevy_ps2.reset_field(name="Weight")
    check("Reset removes the value: the default applies again", "Weight" not in crates[2].keys() and core.source_of(crates[2], core.entry_for(crates[2], "Weight"))[0] == 10)
    bpy.ops.bevy_ps2.add_property(name="Points")
    crates[2]["Points"] = 50
    check("Add a property adds one of the game's own, with its type", isinstance(crates[2]["Points"], int) and crates[2].id_properties_ui("Points").as_dict()["max"] == 1000)
    select(crates[1])
    bpy.ops.bevy_ps2.pick(name="Contents", value="")
    crates[1]["Contents"] = "coin, key"

    # A spawner and what belongs beside it.
    nest = empty("Nest", yard, (6.0, 0.0, 0.0))
    select(nest)
    bpy.ops.bevy_ps2.add_property(name="Spawner")
    bpy.ops.bevy_ps2.pick(name="Spawner", value="Guard")
    bpy.ops.bevy_ps2.set_field(name="SpawnCount")
    nest["SpawnCount"] = 3
    bpy.ops.bevy_ps2.set_field(name="SpawnScatter")
    nest["SpawnScatter"] = 2.0
    rings, _, _ = ui.hint_shapes(nest, core.table())
    check("the spawner's radius is one of the 3D view's rings", [(radius, label) for radius, _, label in rings] == [(2.0, "SpawnScatter 2 m")])
    _, _, lines = ui.hint_shapes(guard, core.table())
    check("the guard's round is drawn as lines to the objects it names", [other.name for other, _ in lines] == ["Post.A", "Post.B"])
    bpy.ops.bevy_ps2.remove_property(name="Spawner")
    check("Remove takes the companions with it", not [key for key in nest.keys()])
    bpy.ops.bevy_ps2.add_property(name="Spawner")
    bpy.ops.bevy_ps2.pick(name="Spawner", value="Guard")
    core.write(nest, core.table().entry("SpawnCount"), 3)
    check("a spawner shows the fields of the kind it makes, to hand on", core.kind_for_fields(nest) == "Guard" and core.entry_for(nest, "Speed")["unit"] == "metres_per_second")

    # -- What the senses and the hit areas draw in the 3D view. --------------------------
    import math as _math
    eye = empty("Eye", yard, (8.0, 0.0, 0.0))
    select(eye)
    eye["LineOfSight"] = 2
    rings, cones, _ = ui.hint_shapes(eye, core.table())
    check("a viewer with nothing else set shows its usual range and cone",
          [(radius, label) for radius, _, label in rings] == [(20.0, "Range 20 m")] and [(reach, round(_math.degrees(half))) for reach, half in cones] == [(20.0, 60)])
    eye["Range"], eye["Cone"] = 12.0, 90.0
    rings, cones, _ = ui.hint_shapes(eye, core.table())
    check("its Range is a ring and its Cone a wedge of that reach",
          [(radius, label) for radius, _, label in rings] == [(12.0, "Range 12 m")] and [(reach, round(_math.degrees(half))) for reach, half in cones] == [(12.0, 90)])
    del eye["LineOfSight"], eye["Range"], eye["Cone"]
    eye["Hitbox"], eye["HitLength"] = 0.2, 1.5
    strokes = ui.hint_shapes_and_strokes(eye, core.table())[3]
    reach = [max(point[axis] for points, _ in strokes for point in points) for axis in range(3)]
    check("a hit area is drawn as its capsule: the radius round, the length along Blender's +Y", [round(v, 6) for v in reach] == [0.2, 1.7, 0.2])
    eye["HitHalf"] = [0.5, 1.0, 0.25]
    strokes = ui.hint_shapes_and_strokes(eye, core.table())[3]
    reach = [max(point[axis] for points, _ in strokes for point in points) for axis in range(3)]
    check("with HitHalf it is drawn as the box", len(strokes) == 6 and reach == [0.5, 1.0, 0.25])
    check("Mask belongs beside a trigger, a collider and a hit area", core.beside(core.table().properties["Mask"]) == ["Trigger", "Collider", "Hitbox"])
    bpy.ops.bevy_ps2.remove_property(name="Hitbox")
    check("removing the hit area takes its length and box with it", not [key for key in eye.keys()])
    eye["GroundProbe"] = 3.0
    strokes = ui.hint_shapes_and_strokes(eye, core.table())[3]
    check("a ground probe is a line down from its lift to its reach", strokes[0][0] == [(0.0, 0.0, 0.5), (0.0, 0.0, -2.5)])
    bpy.data.objects.remove(eye)

    # -- The other types: vector, direction, colour with alpha, mesh, asset. ------------
    select(crates[1])
    bpy.ops.bevy_ps2.set_field(name="Spill")
    check("a vector starts from the default given in Rust (y up), in Blender's axes (z up)", [round(v, 6) for v in crates[1]["Spill"]] == [0.0, 0.0, 0.5] and crates[1].id_properties_ui("Spill").as_dict()["subtype"] == "XYZ")
    crates[1]["Spill"] = [0.5, 0.0, 1.0]
    lid = box("Crate.2.Lid", yard, (2.0, -4.0, 1.0), crates[1])
    select(crates[1])
    spill = core.entry_for(crates[1], "Lid")
    offered = core.candidates(spill, crates[1])
    check("a mesh field's picker offers the scene's mesh objects and no others", "Crate.2.Lid" in offered and "Nest" not in offered and "Post.A" not in offered and "Crate.2" not in offered)
    bpy.ops.bevy_ps2.pick(name="Lid", value="Crate.2.Lid")
    check("and keeps a pointer to the one picked", crates[1]["Lid"] == lid)
    select(nest)
    facing = core.entry_for(nest, "Facing")
    check("an unset direction shows its default in Blender's axes", core.source_of(nest, facing) == ([0.0, 1.0, 0.0], "the default of Guard"))
    bpy.ops.bevy_ps2.set_field(name="Facing")
    check("a direction has Blender's direction ball", nest.id_properties_ui("Facing").as_dict()["subtype"] == "DIRECTION" and [round(v, 6) for v in nest["Facing"]] == [0.0, 1.0, 0.0])
    nest["Facing"] = [1.0, 0.0, 0.0]
    own = box("Lamp.C", yard, (6.0, -5.0, 0.0))
    select(own)
    bpy.ops.bevy_ps2.pick(name="Kind", value="Lamp")
    bpy.ops.bevy_ps2.set_field(name="Glow")
    check("a colour with alpha is four numbers with Blender's colour editor", len(own["Glow"]) == 4 and abs(own["Glow"][3] - 128 / 255) < 0.01 and own.id_properties_ui("Glow").as_dict()["subtype"] == "COLOR_GAMMA")
    own["Glow"] = [0.2, 0.6, 1.0, 0.2]
    select(door)
    leads = core.entry_for(door, "Leads")
    check("an asset field's picker offers what there is of its sort: the levels", core.candidates(leads, door) == ["Yard"])
    bpy.ops.bevy_ps2.pick(name="Leads", value="Yard")
    check("and keeps the name, without the collection's prefix", door["Leads"] == "Yard")
    door["Leads"] = "Wrnog"
    missing = [f.message for f in core.check_scene() if f.thing == "Door"]
    check("a level that is not there is found by the check", missing == ["'Leads' names the level 'Wrnog', which is not there"])
    door["Leads"] = "Yard"

    # -- Copies of a prop: collection instances. ----------------------------------------
    bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children["LVL_Yard"]
    bpy.ops.bevy_ps2.add_kind(kind="Lamp")
    first = bpy.context.object
    check("Add > bevy-ps2 > Lamp places a copy of the kind's prop, in the active collection", first.instance_collection == lamp and first.users_collection[0] == yard)
    check("the copy says what it is a copy of, and takes its kind from the prop's root", core.extras(first) == {"InstanceOf": "PROP_Lamp", "PropSpawn": "Lamp"} and core.kind_for_fields(first) == "Lamp")
    first.name = "Lamp.A"
    entry = core.entry_for(first, "Brightness")
    check("a copy's field shows the prop root's value and says where it is from", core.source_of(first, entry) == (2.0, "the root of PROP_Lamp"))
    check("a field nobody set shows the game's own setting, where it has one", core.source_of(first, core.entry_for(first, "Tint")) == ([1.0, 0.902, 0.706], "the game's setting"))
    second = bpy.data.objects.new("Lamp.B", None)
    second.instance_type, second.instance_collection, second.location = "COLLECTION", lamp, (4.0, 2.0, 0.0)
    yard.objects.link(second)
    unmarked = [f for f in core.check_scene() if f.thing == "Lamp.B"]
    check("a copy placed with Blender's own menu is found by the check", len(unmarked) == 1 and unmarked[0].fix == "stamp")
    bpy.ops.bevy_ps2.mark_copies()
    check("Mark copies writes it", second["PropSpawn"] == "Lamp" and second["InstanceOf"] == "PROP_Lamp")
    select(second)
    bpy.ops.bevy_ps2.set_field(name="Brightness")
    check("a copy's own value starts from the kind's default", second["Brightness"] == 1.0)
    second["Brightness"] = 3.5
    bpy.ops.bevy_ps2.set_field(name="Tint")
    second["Tint"] = [1.0, 0.5, 0.25]
    check("a colour is three numbers with Blender's colour editor", second.id_properties_ui("Tint").as_dict()["subtype"] == "COLOR_GAMMA")
    bot = collection("CH_Guard")
    box("Bot", bot)
    bpy.context.view_layer.active_layer_collection = bpy.context.view_layer.layer_collection.children["LVL_Yard"]
    bpy.ops.bevy_ps2.add_kind(kind="Guard")
    shown = bpy.context.object
    check("a kind that loads its model itself is added as a copy to look at: Kind and no PropSpawn", core.extras(shown) == {"Kind": "Guard", "InstanceOf": "CH_Guard"} and shown.instance_collection == bot)
    shown.name, shown.location = "Guard.Two", (8.0, 0.0, 0.0)
    bpy.ops.bevy_ps2.add_kind(kind="Crate")
    check("a kind without a model is added as an empty in its shape", bpy.context.object.type == "EMPTY" and bpy.context.object.empty_display_type == "CUBE" and bpy.context.object["Kind"] == "Crate")
    bpy.data.objects.remove(bpy.context.object)

    # An object reference is a pointer: it follows a rename.
    select(door)
    bpy.ops.bevy_ps2.pick(name="Opens", value="Lamp.B")
    check("picking an object keeps a pointer to it", door["Opens"] == second)
    second.name = "Lamp.Far"
    check("which follows when the object is renamed", core.extras(door)["Opens"] == {"name": "Lamp.Far", "type": "Object"})
    second.name = "Lamp.B"

    # -- Levels of detail. ---------------------------------------------------------------
    select(ground)
    value, where = core.source_of(ground, core.table().entry("LodTopTriangles"))
    check("a level-of-detail setting shows the value that applies and where from", (value, where) == (4000, "built in for levels"))
    open(os.path.join(game, "assets", "lod.toml"), "w").write("[default]\nLodLevels = 1\n[LVL_Yard]\nLodTopTriangles = 3000\n")
    check("the game's lod.toml is read, the file's own table last", core.source_of(ground, core.table().entry("LodTopTriangles")) == (3000, "assets/lod.toml [LVL_Yard]") and core.source_of(ground, core.table().entry("LodLevels")) == (1, "assets/lod.toml [default]"))
    bpy.ops.bevy_ps2.lod_rows(change=1)
    check("Level + writes the count on the object", ground["LodLevels"] == 2 and "LodDistances" not in ground.keys())
    bpy.ops.bevy_ps2.lod_rows(change=0)
    check("Edit rows writes every level's numbers, by the converter's own rule", ground["LodDistances"].to_list() == [15.0, 30.0] and [round(v, 4) for v in ground["LodTriangles"].to_list()] == [0.25, 0.0625])
    rows = core.lod_preview(ground)
    check("Preview levels works out each version", [row[0] for row in rows] == ["the object", "_LOD1", "_LOD2"] and rows[0][1] == 12 and rows[1][1] == 4 and rows[2][4] == 30.0)
    ground["LodDistances"] = [30.0, 20.0]
    falling = [f for f in core.check_scene() if f.thing == "Ground"]
    check("distances that do not rise are found", len(falling) == 1 and "LodDistances" in falling[0].message)
    ground["LodDistances"] = [20.0, 40.0, 80.0]
    longer = [f for f in core.check_scene() if f.thing == "Ground"]
    check("a list longer than the levels made is found", len(longer) == 1 and "has 3 entries for 2 levels" in longer[0].message)
    ground["LodDistances"] = [20.0, 40.0]
    select(door)
    bpy.ops.bevy_ps2.add_coarser()
    coarse = bpy.data.objects.get("Door_LOD1")
    check("Add a coarser version copies the object as <name>_LOD1 with a distance", coarse is not None and coarse["LodDistance"] == 20.0 and list(coarse.keys()) == ["LodDistance"] and coarse.data != door.data)

    # -- Collections inside collections. -----------------------------------------------
    import json as _json
    import struct as _struct

    def inside(parent, name, thing_name, at):
        made = bpy.data.collections.new(name)
        parent.children.link(made)
        return made, box(thing_name, made, at)

    def in_file(name):
        """The names of the objects Blender's exporter writes for the collection."""
        path = os.path.join(WORK, name + ".nesting.glb")
        bpy.ops.export_scene.gltf(filepath=path, collection=name, use_active_collection=False, export_format="GLB")
        data = open(path, "rb").read()
        length = _struct.unpack("<I", data[12:16])[0]
        return {node.get("name") for node in _json.loads(data[20 : 20 + length]).get("nodes", [])}

    level = core.home_collection(ground)
    tidy, kerb = inside(level, "Kerbs", "Kerb", (20.0, 0.0, 0.0))
    deeper, sign = inside(tidy, "Signs", "Sign", (22.0, 0.0, 0.0))
    check("an object in a plain collection inside a level, at any depth, is a part of that level", core.home_collection(kerb) == level and core.home_collection(sign) == level)
    check("which is what Blender's exporter writes", {"Kerb", "Sign", "Ground"} <= in_file(level.name))
    check("and Check scene has nothing to say about it", core.nesting_findings(bpy.context.scene) == [])
    bin_, bin_box = inside(level, "PROP_Bin", "Bin", (24.0, 0.0, 0.0))
    walls, wall = inside(tidy, "COL_Kerbs", "Wall", (26.0, 0.0, 0.0))
    notes, note = inside(level, "DEV_Notes", "Note", (28.0, 0.0, 0.0))
    off, ghost = inside(level, "Later", "Ghost", (30.0, 0.0, 0.0))
    bpy.context.view_layer.layer_collection.children[level.name].children["Later"].exclude = True
    written = in_file(level.name)
    check("a prop, collision, notes and a switched-off collection inside a level are all written into the level's file", {"Bin", "Wall", "Note", "Ghost"} <= written)
    check("and the prop into its own file as well", in_file("PROP_Bin") == {"Bin"})
    found = {(item.thing, item.level): item.message for item in core.nesting_findings(bpy.context.scene)}
    print("\n".join(f"      {key}: {message}" for key, message in found.items()))
    check("Check scene warns that the nested prop is exported twice, and says what to do", "exported twice" in found.get(("PROP_Bin", "warning"), "") and "collection instance" in found[("PROP_Bin", "warning")])
    check("that nested collision would be drawn", "draws what should only be collided with" in found.get(("COL_Kerbs", "warning"), ""))
    check("that DEV_ does not leave out a collection inside a level", "exported with " + level.name in found.get(("DEV_Notes", "warning"), ""))
    check("and notes that a switched-off collection is exported all the same", "all the same" in found.get(("Later", "note"), "") and len(found) == 4)
    check("the same findings are in Check scene's list", all(any(item.thing == name for item in core.check_scene()) for name in ("PROP_Bin", "COL_Kerbs", "DEV_Notes", "Later")))
    shelf, _ = inside(bpy.context.scene.collection, "Shelf", "Spare", (40.0, 0.0, 0.0))
    level.children.unlink(bin_)
    shelf.children.link(bin_)
    found = [item.thing for item in core.nesting_findings(bpy.context.scene)]
    check("a prop inside a plain collection is in order: only its own file has it", "PROP_Bin" not in found and in_file("PROP_Bin") == {"Bin"} and "Bin" not in in_file(level.name))
    for thing in (kerb, sign, bin_box, wall, note, ghost, bpy.data.objects["Spare"]):
        bpy.data.objects.remove(thing)
    for made in (deeper, walls, tidy, bin_, notes, off, shelf):
        bpy.data.collections.remove(made)

    # -- Check scene, and what it fixes. ------------------------------------------------
    check("a scene made with the panel has nothing wrong", core.check_scene() == [])
    crates[0]["Wieght"] = 5.0
    crates[1]["Weight"] = "heavy"
    guard["WalkSpeed"] = guard["Speed"]
    del guard["Speed"]
    stray = empty("Ghost", yard)
    stray["Kind"] = "Gost"
    root["Brightness"] = 9.0
    bpy.ops.bevy_ps2.check_scene()
    found = {(item.thing, item.level): item.message for item in bpy.context.window_manager.bevy_ps2_findings}
    print("\n".join(f"      {key}: {message}" for key, message in found.items()))
    check("Check scene lists the misspelt name with the one meant", "did you mean 'Weight'" in found.get(("Crate.1", "warning"), ""))
    check("the wrong type", "should be a number" in found.get(("Crate.2", "warning"), ""))
    check("the renamed property", "now called 'Speed'" in found.get(("Guard", "warning"), ""))
    check("the unknown kind, as an error", "no kind called that" in found.get(("Ghost", "error"), ""))
    check("the value out of range", "outside 0 to 4" in found.get(("Lamp", "warning"), ""))
    check("and nothing else", len(found) == 5)
    bpy.ops.bevy_ps2.select_finding(thing="Ghost")
    check("clicking an entry selects its object", bpy.context.object == stray and bpy.context.selected_objects == [stray])
    bpy.ops.bevy_ps2.fix_renamed()
    check("Fix renamed gives the old property its new name and keeps the value", guard.get("Speed") == 3.0 and "WalkSpeed" not in guard.keys())
    select(crates[0])
    bpy.ops.bevy_ps2.rename_property(old="Wieght", new="Weight")
    check("the suggested name's button renames one property (the object's own value wins)", "Wieght" in crates[0].keys())
    del crates[0]["Wieght"]
    crates[1]["Weight"] = 40.0
    root["Brightness"] = 2.0
    bpy.data.objects.remove(stray)
    check("after the fixes the scene is clean again", core.check_scene() == [])

    # -- A collection renamed: the copies follow at the next marking. ------------------
    lamp.name = "PROP_Lantern"
    check("a renamed collection leaves its copies saying the old name", second["PropSpawn"] == "Lamp" and second["InstanceOf"] == "PROP_Lamp")
    stale = [f for f in core.check_scene() if f.thing in ("Lamp.A", "Lamp.B")]
    print("\n".join(f"      {f.thing}: {f.message}" for f in stale))
    check("the check finds both, and says how to mend them", sorted(f.thing for f in stale if f.fix == "stamp") == ["Lamp.A", "Lamp.B"])
    bpy.ops.bevy_ps2.mark_copies()
    check("Mark copies writes the new name on them", second["PropSpawn"] == "Lantern" and second["InstanceOf"] == "PROP_Lantern" and first["PropSpawn"] == "Lantern")
    lamp.name = "PROP_Lamp"
    bpy.ops.bevy_ps2.mark_copies()
    check("and back again", second["PropSpawn"] == "Lamp" and core.check_scene() == [])

    # Things modelled away from the middle come out around their collection's own origin.
    def places(made):
        path = os.path.join(WORK, made.name + ".origin.glb")
        core.export_one(made, path, {"export_format": "GLB"})
        data = open(path, "rb").read()
        length = struct.unpack("<I", data[12:16])[0]
        return {node["name"]: [round(at, 3) for at in node.get("translation", (0, 0, 0))] for node in json.loads(data[20 : 20 + length])["nodes"]}

    far, walls = collection("LVL_Far"), collection("COL_Far")
    mast, sail, wall = box("Mast", far, (50.0, 10.0, 2.0)), box("Sail", far, (0.0, 0.0, 3.0)), box("Reef", walls, (51.0, 10.0, 0.0))
    sail.parent = mast
    check("a collection without an offset is exported where it stands", places(far)["Mast"] == [50.0, 2.0, -10.0])
    far.instance_offset = (50.0, 10.0, 0.0)
    check("with one, around that point; what hangs on an object stays with it", places(far) == {"Mast": [0.0, 2.0, 0.0], "Sail": [0.0, 3.0, 0.0]})
    check("a level's collision lies where the level does", places(walls) == {"Reef": [1.0, 0.0, 0.0]})
    check("and nothing in the .blend has moved", tuple(mast.location) == (50.0, 10.0, 2.0) and tuple(wall.location) == (51.0, 10.0, 0.0))
    reef = collection("PROP_Reef")
    stone = box("Stone", reef, (70.0, 0.0, 0.0))
    reef.instance_offset = (70.0, 0.0, 0.0)
    marker = empty("Reef.A", far, (52.0, 10.0, 0.0))
    marker.instance_type, marker.instance_collection = "COLLECTION", reef
    check("a prop modelled elsewhere comes out at zero", places(reef) == {"Stone": [0.0, 0.0, 0.0]})
    check("and its copy's marker where the copy stands", places(far)["Reef.A"] == [2.0, 0.0, 0.0])
    check("with its offset still in the .blend", tuple(reef.instance_offset) == (70.0, 0.0, 0.0))
    for made in (far, walls, reef):
        for thing in list(made.objects):
            bpy.data.objects.remove(thing)
        bpy.data.collections.remove(made)

    # A text field left empty is still a property of the object.
    blank = box("Door.Blank", yard, (-6.0, 3.0, 0.0))
    select(blank)
    bpy.ops.bevy_ps2.pick(name="Kind", value="Door")
    bpy.ops.bevy_ps2.set_field(name="Sign")
    check("a text field given a value of its own starts empty", blank["Sign"] == "")

    # -- Export, convert, and look in the .scn. -----------------------------------------
    bpy.ops.wm.save_mainfile()
    bpy.ops.bevy_ps2.export()
    assets = os.path.join(game, "assets")
    files = sorted(os.path.relpath(os.path.join(folder, name), assets) for folder, _, names in os.walk(assets) for name in names)
    check("Export writes each collection to its folder in the game's assets", files == ["characters/CH_Guard.glb", "levels/LVL_Yard.glb", "lod.toml", "properties.json", "props/PROP_Lamp.glb"])
    out = os.path.join(WORK, "converted")
    said = ""
    for sub, name in (("props", "PROP_Lamp"), ("levels", "LVL_Yard")):
        ran = subprocess.run([os.environ.get("PYTHON", "python3"), os.path.join(ROOT, "tools", "gltf2scene.py"), os.path.join(assets, sub, name + ".glb"), os.path.join(out, sub), f"{sub}/", f"--properties={listed}", f"--lod-settings={os.path.join(assets, 'lod.toml')}"], capture_output=True, text=True)
        said += ran.stdout + ran.stderr
    print("\n".join("      " + line for line in said.splitlines()))
    check("the converter takes the export without a warning", "warning" not in said and "ERROR" not in said and said.count(".scn:") == 2)
    level = open(os.path.join(out, "levels", "LVL_Yard.scn"), "rb").read()
    prop = open(os.path.join(out, "props", "PROP_Lamp.scn"), "rb").read()
    number = lambda value: struct.pack("<f", value)
    for name, value in (("Kind", b"Guard"), ("Round", b"Post.A, Post.B"), ("Mood", b"alert"), ("Team", number(5.0)), ("Swing", number(math.radians(60.0))),
                        ("Opens", b"Lamp.B"), ("Sign", b"Keep out\nBy order"), ("Contents", b"coin, key"), ("Points", number(50.0)),
                        ("Tint", b"1 0.5 0.25"), ("Spill", b"0.5 1 0"), ("Lid", b"Crate.2.Lid"), ("Facing", b"1 0 0"), ("Glow", b"0.2 0.6 1 0.2"), ("Leads", b"Yard"), ("Brightness", number(3.5)), ("PropSpawn", b"Lamp"), ("Spawner", b"Guard"), ("SpawnCount", number(3.0))):
        check(f"the level's .scn carries {name}", name.encode() in level and value in level)
    exported = open(os.path.join(assets, "levels", "LVL_Yard.glb"), "rb").read()
    check("an empty text is exported, and kept by the converter", b'"Sign":""' in exported.replace(b" ", b"") and level.count(b"Sign") == 2)
    check("the prop's .scn carries its root's defaults", b"Kind" in prop and b"Lamp" in prop and number(2.0) in prop)
    check("what is only for the tools is not in the game's file", b"InstanceOf" not in level and b"LodLevels" not in level)
    check("the copies under the collection instances were left out", level.count(b"Lamp.Head") == 0 and prop.count(b"Lamp.Head") >= 1 and b"Bot" not in level)
    check("the hand-made coarser version went with its object", b"Door_LOD1" not in level or b"Door" in level)

    # -- The list changes (the game was built again): the panel follows. ----------------
    content = json.load(open(listed))
    content["kinds"].append({"name": "Barrel", "about": "Rolls", "group": "Things", "shape": "CIRCLE", "size": 0.5, "fields": [{"name": "Fuse", "type": "number", "default": 3, "about": "Seconds", "group": "", "unit": "seconds"}]})
    for kind in content["kinds"]:
        for field in kind["fields"]:
            if field["name"] == "Brightness":
                field["default"], field["max"] = 1.5, 10
    before = core.State.read_at
    time.sleep(1.1)
    json.dump(content, open(listed, "w"))
    os.utime(listed, (time.time() + 5, time.time() + 5))
    check("the watcher is running", bpy.app.timers.is_registered(ui.watch))
    again = ui.watch()
    check("the watcher reads the changed list by itself and goes on watching", again == 1.5 and "Barrel" in core.table().kinds)
    check("a default changed in Rust is the value of every object that did not set it", core.source_of(bpy.data.objects["Lamp.C"] if "Lamp.C" in bpy.data.objects else lamp_c(yard, core), core.table().entry("Brightness", "Lamp")) == (1.5, "the default of Lamp"))
    check("and the objects that set their own keep it", bpy.data.objects["Lamp.B"]["Brightness"] == 3.5)
    check("an unchanged file is not read again", ui.watch() == 1.5 and core.reload(force=False) is False)
    bpy.ops.bevy_ps2.add_kind(kind="Barrel")
    check("the new kind is in the Add menu at once", bpy.context.object["Kind"] == "Barrel" and bpy.context.object.empty_display_type == "CIRCLE")
    # A property that left the game: red in the panel, a warning in the check.
    content["kinds"] = [kind for kind in content["kinds"] if kind["name"] != "Crate"]
    json.dump(content, open(listed, "w"))
    os.utime(listed, (time.time() + 10, time.time() + 10))
    ui.watch()
    gone = [f for f in core.check_scene() if f.thing.startswith("Crate")]
    check("a kind removed in Rust turns its objects into findings", len(gone) >= 3 and any(f.level == "error" and "no kind called that" in f.message for f in gone))

    # A path chosen by hand is kept relative to the .blend.
    bpy.context.scene.bevy_ps2_list = "//../assets/properties.json"
    check("a list chosen by hand is stored relative to the .blend", os.path.samefile(core.list_path(bpy.context.scene), listed))
    saved = open(bpy.data.filepath, "rb").read()
    check("no folder of this computer is written into the .blend's properties", all(os.sep + "game" + os.sep not in str(value) for thing in bpy.data.objects for value in core.extras(thing).values()) and bool(saved))

    # -- Without the add-on the file is the same file. -----------------------------------
    before_off = {thing.name: core.extras(thing) for thing in bpy.data.objects}
    extras_of = core.extras
    bpy.ops.preferences.addon_disable(module="bevy_ps2_props")
    check("disabled: panels gone, every custom property still there", not hasattr(bpy.types, "BEVYPS2_PT_object_view") and {thing.name: extras_of(thing) for thing in bpy.data.objects} == before_off)
    check("the watcher stopped", not bpy.app.timers.is_registered(ui.watch))


def lamp_c(yard, core):
    """A lamp of the level's own: an object with only its kind."""
    thing = bpy.data.objects.new("Lamp.C", None)
    yard.objects.link(thing)
    thing["Kind"] = "Lamp"
    return thing


try:
    main()
except Exception:
    import traceback

    traceback.print_exc()
    failed.append("the test stopped with an error")
print(f"addon-test: {'PASS' if not failed else 'FAILED: ' + '; '.join(failed)}")
sys.stdout.flush()
os._exit(1 if failed else 0)
