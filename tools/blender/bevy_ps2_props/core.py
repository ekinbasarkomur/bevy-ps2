"""What the add-on knows and does, without any of Blender's panels: finding and reading
the game's list of properties, reading and writing an object's custom properties in the
form each type is kept in, saying where a value comes from, the roles names give, the
checks of a whole scene, and the export.

Everything here works in a Blender without a window (`blender -b`), which is how
tools/blender/test_addon.py checks it.
"""
import json, math, os, re, time

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))


def shared(name):
    """One of the tools' own files the add-on shares with the converter, so that both
    go by the same rules: beside this file in an installed add-on (the zip carries
    copies: tools/blender/build-addon.sh), in tools/ when run from the repository."""
    for folder in (HERE, os.path.dirname(os.path.dirname(HERE))):
        if os.path.isfile(os.path.join(folder, name)):
            return os.path.join(folder, name)
    raise ImportError(f"bevy-ps2 properties: {name} is missing from the add-on's folder")


def module(name):
    import importlib.util

    spec = importlib.util.spec_from_file_location(f"bevy_ps2_shared_{name}", shared(name + ".py"))
    made = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(made)
    return made


props, lod = module("props"), module("lod")

ROLES = {"LVL_": ("level", "levels"), "COL_": ("collision", "collision"), "PROP_": ("prop", "props"),
         "CH_": ("character", "characters"), "DEV_": ("developer", None)}
ROLE_TEXT = {
    "level": "a level, exported to assets/levels/",
    "collision": "a level's collision (never drawn), exported to assets/collision/",
    "prop": "a prop, exported to assets/props/",
    "character": "a character, exported to assets/characters/",
    "developer": "for the people who make the game: not exported",
    None: "not exported (no LVL_, COL_, PROP_ or CH_ at the start of its name)",
}
PICTURES = (".png", ".jpg", ".jpeg", ".bmp", ".qoi")
FILES = {"texture": PICTURES, "sound": (".wav",), "music": (".mp3", ".ogg", ".flac", ".m4a", ".wav")}
UNITS = {"metres": "DISTANCE", "seconds": "TIME_ABSOLUTE", "metres_per_second": "VELOCITY",
         "degrees": "ANGLE", "degrees_per_second": "ANGLE", "percent": "FACTOR"}
UNIT_WORD = {"metres": " m", "seconds": " s", "metres_per_second": " m/s", "degrees": "°", "degrees_per_second": "°/s", "percent": ""}
ANGLES = ("degrees", "degrees_per_second")


# -- The list file ---------------------------------------------------------------------
class State:
    """The list that is loaded, and when it was read."""

    table = None  # props.Table
    path = ""  # the file it came from; "" for the engine's own table
    stamp = 0.0  # the file's date when it was read
    read_at = ""  # the time of day it was read, for the panel
    error = ""


def engine_table():
    with open(shared("engine-properties.json"), encoding="utf-8") as file:
        return props.Table(props.merge({}, json.load(file), ""))


def game_folder(start):
    """The game a .blend belongs to: the nearest folder above it that has
    assets/properties.json, or a Cargo.toml beside a folder assets/. None if there is none."""
    folder = os.path.abspath(start)
    for _ in range(12):
        if os.path.isfile(os.path.join(folder, "assets", "properties.json")):
            return folder
        if os.path.isfile(os.path.join(folder, "Cargo.toml")) and os.path.isdir(os.path.join(folder, "assets")):
            return folder
        above = os.path.dirname(folder)
        if above == folder:
            break
        folder = above
    return None


def list_path(scene):
    """The list file to read: the one the scene names, or the one of the game the
    .blend is in. "" when neither is there."""
    chosen = getattr(scene, "bevy_ps2_list", "") if scene else ""
    if chosen:
        return bpy.path.abspath(chosen)
    if bpy.data.filepath:
        game = game_folder(os.path.dirname(bpy.data.filepath))
        if game:
            return os.path.join(game, "assets", "properties.json")
    return ""


def assets_folder(scene):
    """The game's assets folder: the one the scene names, the list file's own, or the
    `assets` of the game the .blend is in."""
    chosen = getattr(scene, "bevy_ps2_assets", "") if scene else ""
    if chosen:
        return bpy.path.abspath(chosen)
    path = list_path(scene)
    if path:
        return os.path.dirname(path)
    return ""


def reload(scene=None, force=True):
    """Reads the list again if its file has changed (or `force`). True if it was read."""
    scene = scene or bpy.context.scene
    path = list_path(scene)
    path = path if os.path.isfile(path) else ""
    stamp = os.path.getmtime(path) if path else 0.0
    if not force and State.table is not None and path == State.path and stamp == State.stamp:
        return False
    try:
        State.table = props.Table.load(path) if path else engine_table()
        State.error = ""
    except (OSError, ValueError, KeyError) as error:
        State.table = State.table or engine_table()
        State.error = f"could not read the list: {error}"
    State.path, State.stamp = path, stamp
    State.read_at = time.strftime("%H:%M:%S")
    return True


def table():
    if State.table is None:
        reload()
    return State.table


# -- Values ----------------------------------------------------------------------------
def python_value(value):
    """A custom property's value as plain Python, as the glTF exporter would write it."""
    if isinstance(value, bpy.types.ID):
        return {"name": value.name, "type": type(value).__name__}
    if hasattr(value, "to_list"):
        return [python_value(v) for v in value.to_list()]
    if hasattr(value, "to_dict"):
        return value.to_dict()
    return value


def extras(thing):
    """An object's custom properties as plain Python (Blender's own left out)."""
    return {key: python_value(thing[key]) for key in thing.keys() if key not in ("_RNA_UI", "cycles")}


def kind_of(thing):
    name = table().kind_property
    value = thing.get(name)
    return value if isinstance(value, str) else None


def prop_root(collection):
    """The root of a prop or character collection: its first top-level object, by name."""
    if collection is None:
        return None
    inside = set(collection.objects)
    tops = sorted((o for o in collection.objects if o.parent not in inside), key=lambda o: o.name)
    return tops[0] if tops else None


def copy_root(thing):
    """For a collection instance: the root object of the collection it is a copy of."""
    if getattr(thing, "instance_type", None) == "COLLECTION":
        return prop_root(thing.instance_collection)
    return None


def beside(entry):
    """The properties this one belongs beside (its `companion_of`: one name or several)."""
    of = entry.get("companion_of") or []
    return [of] if isinstance(of, str) else list(of)


def kind_for_fields(thing):
    """The kind whose fields the object shows: its own; for a copy its prop's; for a
    spawner the kind it makes (its other properties are handed to each one made)."""
    kind = kind_of(thing)
    if kind is None and copy_root(thing) is not None:
        kind = kind_of(copy_root(thing))
    if kind is None and isinstance(thing.get("Spawner"), str) and thing["Spawner"] in table().kinds:
        kind = thing["Spawner"]
    return kind


def entry_for(thing, name):
    return table().entry(name, kind_for_fields(thing))


def blender_axes(entry, values):
    """A vector or direction of the game's (y up), as given in Rust, in Blender's axes
    (z up), as the object's property holds it: the converter turns it back."""
    if entry.get("type") in ("vector3", "direction") and isinstance(values, (list, tuple)) and len(values) == 3:
        x, y, z = values
        return [x, -z + 0.0, y]
    return values


def default_value(entry):
    """What a field is when nothing sets it, in the form Blender keeps it."""
    kind, default = entry.get("type", "any"), entry.get("default")
    if entry.get("array"):
        values = default if isinstance(default, list) else [default or 0.0]
        return [float(v) for v in values] or [0.0]
    if kind == "angle" or entry.get("unit") in ANGLES:
        return math.radians(float(default or 0.0))
    if kind == "number":
        return float(default or 0.0)
    if kind in ("whole", "flags"):
        return int(default or 0)
    if kind == "switch":
        return bool(default)
    if kind == "choice":
        return default or (entry.get("choices") or [""])[0]
    if kind in props.VECTOR_SIZE:
        size = props.VECTOR_SIZE[kind][0]
        values = list(default) if isinstance(default, list) else [1.0 if kind.startswith("color") else 0.0] * size
        return blender_axes(entry, [float(v) for v in values])
    if kind == "marker":
        return True
    if kind in ("text", "multiline", "object", "mesh", "asset", "any"):
        return default or ""
    return default if default is not None else ""


def editor_settings(entry):
    """How Blender's own editor for the property is set up: range, step, unit, tooltip."""
    kind = entry.get("type", "any")
    out = {}
    if entry.get("about"):
        out["description"] = entry["about"]
    numeric = kind in ("number", "whole", "angle") or entry.get("array")
    if numeric:
        angle = kind == "angle" or entry.get("unit") in ANGLES
        whole = kind == "whole" and not entry.get("array")
        for key in ("min", "max"):
            if key in entry:
                value = math.radians(entry[key]) if angle else entry[key]
                out[key] = out["soft_" + key] = int(value) if whole else float(value)
        if not whole:
            if entry.get("step"):
                # (Blender counts a float's step in hundredths.)
                out["step"] = (math.radians(entry["step"]) if angle else entry["step"]) * 100.0
            subtype = UNITS.get("degrees" if angle else entry.get("unit", ""))
            if subtype:
                out["subtype"] = subtype
    elif kind in ("color", "color_alpha"):
        out.update(subtype="COLOR_GAMMA", min=0.0, max=1.0, soft_min=0.0, soft_max=1.0)
    elif kind == "direction":
        out.update(subtype="DIRECTION")
    elif kind in ("vector2", "vector3"):
        out.update(subtype="XYZ" if kind == "vector3" else "NONE")
    elif kind == "flags":
        out.update(min=0, max=max(0, (1 << len(entry.get("choices", []))) - 1))
    return out


def write(thing, entry, value=None):
    """Sets the property `entry` describes on `thing`, as a plain custom property of the
    right form, with Blender's editor set up for it. `value` None: the default."""
    name = entry["name"]
    if value is None:
        value = default_value(entry)
    if name in thing.keys():
        del thing[name]
    thing[name] = value
    try:
        settings = editor_settings(entry)
        if isinstance(value, bpy.types.ID):
            settings = {"description": entry.get("about", ""), "id_type": "OBJECT"}
        if settings:
            thing.id_properties_ui(name).update(**settings)
    except (TypeError, ValueError):
        pass  # the value is kept; only the editor's niceties are missing
    return value


def remove(thing, name):
    if name in thing.keys():
        del thing[name]


def shown(entry, value):
    """A value in words, for a field that is not set: the default and its unit."""
    kind = entry.get("type", "any")
    unit = entry.get("unit", "degrees" if kind == "angle" else "")
    if value is None:
        return "not set"
    if isinstance(value, bool) or kind == "switch":
        return "on" if value else "off"
    if kind == "flags":
        names = [name for bit, name in enumerate(entry.get("choices", [])) if int(value) >> bit & 1]
        return ", ".join(names) or "none"
    if isinstance(value, (int, float)):
        if unit == "percent":
            return f"{value * 100:g} %"
        return f"{value:g}{UNIT_WORD.get(unit, '')}"
    if isinstance(value, (list, tuple)):
        return " ".join(f"{v:.3g}" if isinstance(v, float) else f"{v}" for v in value) or "none"
    return f"{value}" if value != "" else "empty"


def source_of(thing, entry):
    """For a field the object does not set itself: (the value that applies, where it
    comes from). A copy takes its prop root's value; then the kind's default."""
    name = entry["name"]
    if entry.get("lod"):
        return lod_source(thing, name)
    root = copy_root(thing)
    if root is not None and name in root.keys():
        value = python_value(root[name])
        if entry.get("type") == "angle" and isinstance(value, (int, float)):
            value = math.degrees(value)
        return props.plain(value), f"the root of {thing.instance_collection.name}"
    if name in table().settings:
        value = table().settings[name]
        numbers = props.numbers_of(value) if isinstance(value, str) and entry.get("type") in props.VECTOR_SIZE else None
        return blender_axes(entry, numbers) or value, "the game's setting"
    kind = kind_for_fields(thing)
    known = table().kinds.get(kind, {}).get("fields", []) if kind else []
    default = blender_axes(entry, entry.get("default"))
    if any(field["name"] == name for field in known):
        return default, f"the default of {kind}"
    return default, "the default"


# -- Levels of detail --------------------------------------------------------------------
EXPORTED = ("level", "collision", "prop", "character")


def exported_above(collection):
    """The nearest collection `collection` is inside, at any depth, that is exported
    (LVL_, COL_, PROP_, CH_), or None. Blender's exporter writes a collection with
    everything in the collections inside it, whatever those are called."""
    seen, open_ = set(), [collection]
    while open_:
        below = open_.pop(0)
        for above in bpy.data.collections:
            if above.name in seen or below.name not in above.children:
                continue
            seen.add(above.name)
            if role_of(above.name)[0] in EXPORTED:
                return above
            open_.append(above)
    return None


def home_collection(thing):
    """The exported collection an object is in, or None: its own collection if that
    has a role, else the nearest exported one its collection is inside (a plain
    collection inside LVL_City is a part of that level)."""
    for collection in thing.users_collection:
        if role_of(collection.name)[0] in EXPORTED:
            return collection
    for collection in thing.users_collection:
        above = exported_above(collection)
        if above:
            return above
    return None


def switched_off(scene):
    """The names of the collections excluded from the scene's view layers."""
    out = set()

    def walk(layer):
        if layer.exclude:
            out.add(layer.collection.name)
        for child in layer.children:
            walk(child)

    for view_layer in scene.view_layers:
        walk(view_layer.layer_collection)
    return out


def nesting_findings(scene):
    """What a collection inside an exported collection will do that it does not look
    like: the exporter writes a collection with everything inside it."""
    out, off = [], switched_off(scene)
    for collection in bpy.data.collections:
        above = exported_above(collection)
        if above is None:
            continue
        role, folder = role_of(collection.name)
        if role in EXPORTED:
            twice = f"is inside {above.name}: its objects are exported twice, to {folder}/{collection.name}.glb and as a part of {above.name}"
            cure = {"prop": f"Move it out of {above.name} and place copies with a collection instance",
                    "character": f"Move it out of {above.name} and place copies with a collection instance",
                    "collision": f"Move it out of {above.name}, or the level draws what should only be collided with",
                    "level": f"Move it out of {above.name}"}[role]
            out.append(Finding("warning", collection.name, f"{twice}. {cure}"))
        elif role == "developer":
            out.append(Finding("warning", collection.name, f"is inside {above.name}: DEV_ leaves a collection out only when it is not inside an exported one. Its objects are exported with {above.name}. Move it out"))
        elif collection.name in off:
            out.append(Finding("note", collection.name, f"is switched off in the view layer, and is inside {above.name}: its objects are exported with it all the same"))
    return out


def lod_layers(thing):
    """The level-of-detail settings that apply to an object before its own properties,
    as layers from the weakest: [(where, {setting: value})]."""
    home = home_collection(thing)
    stem = home.name if home else ""
    folder = role_of(stem)[1] or ""
    layers = [("built in", dict(lod.DEFAULTS))]
    if lod.KIND_DEFAULTS.get(folder):
        layers.append((f"built in for {folder}", dict(lod.KIND_DEFAULTS[folder])))
    path = os.path.join(assets_folder(bpy.context.scene), "lod.toml")
    if os.path.isfile(path):
        try:
            tables = lod.read_toml(path)
        except Exception:  # a file the converter would refuse too
            tables = {}
        for name in ("default", folder, stem):
            if name and isinstance(tables.get(name), dict):
                layers.append((f"assets/lod.toml [{name}]", lod.clean(tables[name], name, [])))
    return layers


def lod_source(thing, name):
    value, where = None, "built in"
    for label, layer in lod_layers(thing):
        if name in layer:
            value, where = layer[name], label
    return value, where


def lod_settings(thing):
    """Every level-of-detail setting as it applies to the object, its own included."""
    out = {}
    for _, layer in lod_layers(thing):
        out.update(layer)
    out.update(lod.clean({k: v for k, v in extras(thing).items() if k in lod.KEYS}, thing.name, []))
    return out


def triangles_of(thing):
    """How many triangles a mesh object has, with its modifiers applied."""
    if thing.type != "MESH":
        return 0
    try:
        evaluated = thing.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh = evaluated.to_mesh()
        mesh.calc_loop_triangles()
        count = len(mesh.loop_triangles)
        evaluated.to_mesh_clear()
        return count
    except RuntimeError:
        return sum(len(p.vertices) - 2 for p in thing.data.polygons)


def texture_side(thing):
    """The longest side of the largest picture the object's materials use (0: none)."""
    longest = 0
    for slot in getattr(thing, "material_slots", []):
        tree = slot.material.node_tree if slot.material and slot.material.use_nodes else None
        for node in tree.nodes if tree else []:
            if node.type == "TEX_IMAGE" and node.image:
                longest = max(longest, *node.image.size)
    return longest


def lod_preview(thing, max_size=256):
    """What the converter would make of a mesh object: one row for the object itself
    and one for each coarser version, as (label, triangles, texture side, colours,
    distance). The same arithmetic as the converter's (tools/lod.py); the triangles of
    a coarser version are its target, which the simplifier may not quite reach."""
    settings = lod_settings(thing)
    source = triangles_of(thing)
    if settings["NoAutoLod"]:
        return [("as exported", source, texture_side(thing), 255, 0.0)]
    top = lod.target(settings["LodTopTriangles"], source)
    side = texture_side(thing)
    limit = int(settings["LodTopTexture"]) or max_size
    top_side = min(side, limit) if side else 0
    rows = [("the object", top, top_side, 255, 0.0)]
    for level, (triangles, texture, colours, distance) in enumerate(lod.expand(settings, top_side), 1):
        rows.append((f"_LOD{level}", lod.target(triangles, top), min(texture, top_side) if texture else top_side, colours, distance))
    return rows


# -- Names and roles -----------------------------------------------------------------------
def role_of(name):
    """What a collection's name makes it: (role, the assets folder it is exported to)."""
    for prefix, (role, folder) in ROLES.items():
        if name.startswith(prefix):
            return role, folder
    return None, None


def set_role(collection, prefix):
    """Renames a collection so that it has the role `prefix` gives ("" for none)."""
    name = collection.name
    for known in ROLES:
        if name.startswith(known):
            name = name[len(known) :]
            break
    collection.name = prefix + name
    return collection.name


def coarser_base(name):
    """For an object named `<name>_LOD<k>`: (name, k). Otherwise None."""
    found = re.fullmatch(r"(.+)_LOD(\d+)", name)
    return (found.group(1), int(found.group(2))) if found else None


def add_coarser(thing):
    """A copy of the object beside it, named as its next coarser version."""
    base = coarser_base(thing.name)
    base = base[0] if base else thing.name
    level = 1
    while bpy.data.objects.get(f"{base}_LOD{level}"):
        level += 1
    copy = thing.copy()
    if thing.data:
        copy.data = thing.data.copy()
    copy.name = f"{base}_LOD{level}"
    for collection in thing.users_collection:
        collection.objects.link(copy)
    for key in list(copy.keys()):
        del copy[key]
    write(copy, table().entry("LodDistance"), 20.0 * level)
    return copy


def brings_model(thing, collection):
    """Whether the object's own kind loads `collection` itself in the game (its `model`
    in Rust names it, and the collection's root is not of that kind already): then the
    copy shown in Blender is only for looking at, and the object must not also ask for
    the prop with `PropSpawn`."""
    kind = kind_of(thing)
    if not kind or table().kinds.get(kind, {}).get("model") != collection.name:
        return False
    root = prop_root(collection)
    return root is None or kind_of(root) != kind


def stamp_instances(scene=None):
    """Writes on every collection instance which collection it is a copy of
    (`InstanceOf`), since the export does not say, and `PropSpawn` on a copy of a prop
    (unless the object's own kind loads that prop itself). Returns how many changed."""
    changed = 0
    for thing in (scene or bpy.context.scene).objects:
        collection = thing.instance_collection if thing.instance_type == "COLLECTION" else None
        if collection is None:
            continue
        if thing.get("InstanceOf") != collection.name:
            thing["InstanceOf"] = collection.name
            changed += 1
        if brings_model(thing, collection):
            if "PropSpawn" in thing.keys():
                del thing["PropSpawn"]
                changed += 1
        elif collection.name.startswith("PROP_"):
            name = collection.name[len("PROP_") :]
            if thing.get("PropSpawn") != name:
                thing["PropSpawn"] = name
                changed += 1
    return changed


# -- What a picker offers ------------------------------------------------------------------
def files_in(folder, endings):
    out = []
    for root, folders, names in os.walk(folder):
        folders[:] = sorted(f for f in folders if not f.startswith("."))
        for name in sorted(names):
            stem, ending = os.path.splitext(name)
            if ending.lower() in endings:
                out.append(os.path.relpath(os.path.join(root, stem), folder).replace(os.sep, "/"))
    return out


def candidates(entry, thing=None, scene=None):
    """The values a picker offers for a field: names of objects, collections, kinds,
    files, as fits its type."""
    scene = scene or bpy.context.scene
    kind, asset = entry.get("type"), entry.get("asset")
    assets = assets_folder(scene)

    def collections(prefix, keep):
        names = {c.name for c in bpy.data.collections if c.name.startswith(prefix)}
        folder = os.path.join(assets, ROLES[prefix][1]) if assets else ""
        if os.path.isdir(folder):
            names |= {os.path.splitext(n)[0] for n in os.listdir(folder) if n.startswith(prefix) and n.lower().endswith((".glb", ".gltf"))}
        return sorted(name if keep else name[len(prefix) :] for name in names)

    if kind == "choice":
        return list(entry.get("choices", []))
    if kind in ("object", "mesh"):
        return sorted(o.name for o in scene.objects if o != thing and (kind == "object" or o.type == "MESH"))
    if asset == "kind":
        return sorted(table().kinds)
    if asset == "prop":
        return collections("PROP_", False)
    if asset == "character":
        return collections("CH_", False)
    if asset == "level":
        return collections("LVL_", False)
    if asset == "scene":
        return collections("PROP_", True) + collections("CH_", True)
    if asset == "spawn_point":
        return sorted({o["SpawnPoint"] if isinstance(o.get("SpawnPoint"), str) and o["SpawnPoint"] else o.name for o in scene.objects if "SpawnPoint" in o.keys()})
    if asset == "animation":
        names = set()
        for o in bpy.data.objects:
            for track in o.animation_data.nla_tracks if o.animation_data else []:
                names.add(track.name)
        return sorted(names)
    if asset in FILES:
        return files_in(assets, FILES[asset]) if os.path.isdir(assets) else []
    return []


# -- Checking a whole scene ------------------------------------------------------------------
class Finding:
    def __init__(self, level, thing, message, name="", fix=""):
        self.level, self.thing, self.message, self.name, self.fix = level, thing, message, name, fix

    def __repr__(self):
        return f"{self.level}: {self.thing}: {self.message}"


def check_scene(scene=None):
    """Everything wrong in the file, in one list: properties (the same checks as the
    converter's), references, names and roles, collection instances, levels of detail."""
    scene = scene or bpy.context.scene
    known = table()
    out = []
    names = {o.name for o in scene.objects}
    assets = assets_folder(scene)
    for thing in scene.objects:
        mine = extras(thing)
        mine.pop("InstanceOf", None)
        for problem in props.check_object(mine, known, names):
            fix = problem.suggestion if known.old_name(problem.name, mine) else ""
            out.append(Finding(problem.level, thing.name, problem.message, problem.name, fix))
        # What a name or a picker's choice points at.
        for name, value in mine.items():
            entry = known.entry(name, kind_for_fields(thing))
            if not entry or entry.get("type") != "asset" or entry.get("asset") == "kind":
                continue
            offered = candidates(entry, thing, scene)
            for one in props.list_of(props.plain(value)) or []:
                one = props.strip_prefix(one, entry, name) if isinstance(one, str) else one
                if isinstance(one, str) and one and one not in offered and (offered or entry["asset"] not in FILES or assets):
                    out.append(Finding("warning", thing.name, f"'{name}' names the {entry['asset'].replace('_', ' ')} '{one}', which is not there", name))
        unread = name_unregistered(thing, mine, known)
        if unread:
            out.append(Finding("warning", thing.name, f"'{unread}' is read only by a game that registers it, and this one does not", unread))
        if thing.instance_type == "COLLECTION" and thing.instance_collection:
            if thing.get("InstanceOf") != thing.instance_collection.name:
                out.append(Finding("warning", thing.name, f"a copy of {thing.instance_collection.name} that does not say so yet: press Mark copies (the export does it too)", "InstanceOf", "stamp"))
            if role_of(thing.instance_collection.name)[0] not in ("prop", "character"):
                out.append(Finding("warning", thing.name, f"a copy of {thing.instance_collection.name}, which is neither a PROP_ nor a CH_ collection: the game cannot place it", "InstanceOf"))
        base = coarser_base(thing.name)
        if base and base[0] not in names:
            out.append(Finding("warning", thing.name, f"named as a coarser version of '{base[0]}', and there is no object called that"))
        if base and base[0] in names and thing.parent != scene.objects[base[0]].parent:
            out.append(Finding("warning", thing.name, f"a coarser version of '{base[0]}' with another parent: it belongs beside it"))
        if home_collection(thing) is None and mine and not base:
            out.append(Finding("note", thing.name, "has properties and is in no exported collection (LVL_, COL_, PROP_, CH_): the game never sees it"))
    out += nesting_findings(scene)
    for collection in bpy.data.collections:
        role, _ = role_of(collection.name)
        if role is None and re.match(r"(?i)(lvl|col|prop|ch|dev)_", collection.name):
            out.append(Finding("warning", collection.name, "a collection whose prefix is not in capitals: it is not exported", fix="prefix"))
        if role == "collision" and not bpy.data.collections.get("LVL_" + collection.name[4:]):
            out.append(Finding("note", collection.name, f"collision without a level LVL_{collection.name[4:]}"))
        if role in ("prop", "character"):
            inside = set(collection.objects)
            tops = [o for o in collection.objects if o.parent not in inside]
            if len(tops) > 1 and any(extras(o) for o in tops):
                root = prop_root(collection)
                out.append(Finding("note", collection.name, f"has {len(tops)} top-level objects: only the first by name, '{root.name}', is its root, whose properties copies may set"))
    return out


def name_unregistered(thing, mine, known):
    """The first property of an object that only a registering game reads, and that this
    game does not register. None if there is none (or no game's list is loaded)."""
    if not State.path:
        return None
    kind = kind_for_fields(thing)
    for name in mine:
        entry = known.entry(name, kind)
        if entry and entry is known.properties.get(name) and entry.get("reads") == "game" and not entry.get("registered") \
                and not entry.get("companion_of") and not entry.get("arrives_with"):
            return name
    return None


def fix_renamed(scene=None):
    """Gives every property that has been renamed in the game its new name, keeping its
    value. Returns how many were renamed."""
    scene = scene or bpy.context.scene
    known, count = table(), 0
    for thing in scene.objects:
        for old in [key for key in thing.keys() if known.old_name(key, thing.keys())]:
            new = known.renamed[old]
            if new not in thing.keys():
                value = thing[old]
                entry = known.entry(new, kind_for_fields(thing))
                del thing[old]
                write(thing, entry, value.to_list() if hasattr(value, "to_list") else value)
                count += 1
    return count


# -- The export --------------------------------------------------------------------------
def origin_of(collection):
    """The point of the .blend that is the zero of the collection's file: Blender's own
    "Instance Offset" of a collection (Properties, Collection tab, Instancing), which is also
    the point a collection instance is drawn from. Collision without one lies where its
    level does."""
    offset = collection.instance_offset.copy()
    if collection.name.startswith("COL_") and offset.length_squared == 0.0:
        level = bpy.data.collections.get("LVL_" + collection.name[4:])
        offset = level.instance_offset.copy() if level else offset
    return offset


def brings_file(thing):
    """Whether the object is a copy of a collection that has a file of its own."""
    return thing.instance_type == "COLLECTION" and thing.instance_collection is not None and role_of(thing.instance_collection.name)[1] is not None


def export_one(collection, path, options):
    """Writes the collection's file, around its own origin: things modelled side by side
    in one .blend each come out at zero, as the copies in Blender show them."""
    origin = origin_of(collection)
    # Blender writes a collection instance moved back by the offset of what it shows, for
    # the copy under it to lie right. Here that copy is dropped, its own file is around
    # the offset already, and the marker is an object of the game: it must stand where it
    # stands. So the offsets are 0 while the file is written.
    shown = {thing.instance_collection for thing in collection.all_objects if brings_file(thing)}
    offsets = [(other, other.instance_offset.copy()) for other in shown]
    moved = [thing for thing in collection.all_objects if thing.parent is None] if origin.length_squared else []
    kept = [thing.location.copy() for thing in moved]
    try:
        for thing in moved:
            thing.location -= origin
        for other, _ in offsets:
            other.instance_offset = (0.0, 0.0, 0.0)
        bpy.ops.export_scene.gltf(filepath=path, collection=collection.name, use_active_collection=False, **options)
    finally:
        for thing, place in zip(moved, kept):
            thing.location = place
        for other, offset in offsets:
            other.instance_offset = offset


def export_all(scene=None, folder=None):
    """Exports every collection that has a role as the converter expects it, each to
    its folder in the game's assets: assets/levels/LVL_Yard.glb and so on. Returns the
    files written. The settings are the ones docs/BLENDER.md asks for, from the list."""
    scene = scene or bpy.context.scene
    folder = folder or assets_folder(scene)
    if not folder:
        raise RuntimeError("no assets folder: save the .blend inside a game's folder, or choose the folder in the Game panel")
    stamp_instances(scene)
    options = dict(table().content.get("export") or {"export_format": "GLB", "export_extras": True})
    written = []
    for collection in bpy.data.collections:
        role, sub = role_of(collection.name)
        if sub is None or not scene.user_of_id(collection):
            continue
        os.makedirs(os.path.join(folder, sub), exist_ok=True)
        path = os.path.join(folder, sub, collection.name + ".glb")
        export_one(collection, path, options)
        written.append(path)
    return written


# -- Adding an object of a kind ---------------------------------------------------------------
def add_kind_object(name, location=(0.0, 0.0, 0.0), context=None):
    """A new object of the kind `name`: a copy of the collection the kind looks like if
    the file has it, otherwise an empty in the kind's shape and colour."""
    context = context or bpy.context
    kind = table().kinds.get(name, {})
    thing = bpy.data.objects.new(name, None)
    thing.location = location
    model = bpy.data.collections.get(kind.get("model", "")) if kind.get("model") else None
    if model is not None:
        thing.instance_type, thing.instance_collection = "COLLECTION", model
    else:
        thing.empty_display_type = kind.get("shape", "PLAIN_AXES")
        thing.empty_display_size = kind.get("size", 1.0)
    if kind.get("color"):
        thing.color = (*kind["color"], 1.0)
    (context.collection or context.scene.collection).objects.link(thing)
    # A copy of a prop that is of this kind already (its root says so) needs no Kind of
    # its own: it is a plain copy.
    if model is None or kind_of(prop_root(model)) != name:
        thing[table().kind_property] = name
    stamp_instances(context.scene)
    return thing
