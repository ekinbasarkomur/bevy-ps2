#!/usr/bin/env python3
"""Converts a glTF scene (what Blender exports) into the compact scene file a PS2 game loads.

    tools/gltf2scene.py LVL_Island.glb [out-folder [name-prefix]]

In Blender: export the collection as glTF 2.0, format "glTF Binary (.glb)", with "+Y Up"
left on and "Custom Properties" switched on (Include > Data).

Writes `<name>.scn` and one `<name>.<n>.qoi` picture per texture (`../shared/<x>.qoi` for
an image called `SHARED_<x>`) into the output folder
(default: next to the input). `name-prefix` is the folder inside the game's assets the
files will be loaded from (`levels/`), so the scene can name its textures. A game loads
the result with `Scenes::load("levels/LVL_Island.scn", ..)`.

What is carried over:
  - objects with their names, parents, positions, rotations and scales
  - meshes: positions, normals, texture coordinates, vertex colours, triangles
  - materials: base colour, base colour texture, unlit, double-sided, alpha mode.
    A material made with an Emission shader (or with a colour plugged straight into the
    material's output) is "baked": it is shown exactly as painted, with no light on it
  - textures: resized to powers of two (at most 256 pixels a side by default, see --max-size)
    and reduced to 256 colours, which is what fits a PS2's video memory
  - cameras (field of view, near, far) and sun lights (direction, colour, strength:
    1.0 in Blender is full brightness)
  - animations of objects moving, turning and scaling
  - animation events: a custom property `Event.<animation>.<name>` of any object, whose
    value is a time or a list of times in seconds into that animation. (Also a custom
    property of an action, by the event's name alone, where the exporter writes those:
    it does in its "Actions" animation mode, not in "NLA Tracks".)
  - custom properties of objects (numbers, on/off, text; a list of numbers as text with
    spaces between, a list of names with commas between, a pointer to an object or a
    collection as its name): the game reads them to give objects behaviour. With the
    game's list of them (`--properties=<assets>/properties.json`, which tools/assets.py
    passes when the file is there; tools/props.py, docs/workflow/) every object's
    properties are checked: an unknown name, a value of the wrong type or out of its
    range is a warning, a `Kind` the game does not have stops the build
    (`--unknown-kind=warn` makes that a warning too).
  - copies of props placed as collection instances: an empty with a `PropSpawn` property
    (or `InstanceOf` = the collection's whole name, which is not kept) keeps its place
    and properties and loses the copy of the collection's objects under it (the game
    spawns the prop there). The engine itself knows a few (docs/BLENDER.md): among them
    `ScrollU` and `ScrollV` (numbers: a texture that moves) and `NoFog`
  - armatures: bones and each corner's two strongest bone weights
  - levels of detail (tools/lod.py, docs/lod.md): a mesh over its triangle budget is
    simplified, and coarser versions `<name>_LOD1`, ... are added as asked, by the
    game's settings (`--lod-settings=<assets>/lod.toml`, which tools/assets.py passes)
    and the objects' custom properties; `--lod-cache=<folder>` remembers the results
  - pieces for the draw distance (docs/draw-distance.md): a mesh object with the
    setting `DrawCell` (metres; a custom property of the object, or `DrawCell` in the
    game's `lod.toml` for every model, a folder or a file, or `--draw-cell=<metres>`)
    is cut into pieces over a grid of that size, each drawn or left out by itself.
    0, the default, cuts nothing
Not carried over: shape keys, roughness/metal/normal maps, anything
else a PS2 could not draw anyway. The tool says what it left out.

The file format is described in crates/bevy_ps2/src/scene.rs, which reads it.
"""
import io, json, math, os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lod, props, qoi

VERSION = 3
COMPONENT = {5120: "b", 5121: "B", 5122: "h", 5123: "H", 5125: "I", 5126: "f"}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
# Largest value of a normalised integer type, for turning it into 0..1.
FULL = {"b": 127.0, "B": 255.0, "h": 32767.0, "H": 65535.0}


def screen_value(linear):
    """A colour channel as it must be stored to look right on a TV.

    glTF, like Blender, keeps material colours and vertex colours as amounts of light
    ("linear"). A screen expects the usual sRGB encoding, which is what pictures already
    hold. Writing the linear number straight to a byte makes everything far too dark:
    Blender's middle grey, 0.214, would arrive as 55 instead of 128."""
    linear = min(1.0, max(0.0, linear))
    encoded = 12.92 * linear if linear <= 0.0031308 else 1.055 * linear ** (1 / 2.4) - 0.055
    return min(255, max(0, int(encoded * 255 + 0.5)))


def light_value(linear):
    """A light's colour channel times its strength, as the number colours on screen are
    multiplied by. Up to 1 it follows the screen's encoding, like every other colour;
    above 1 (a light stronger than full) it carries on along the same kind of curve."""
    if linear <= 1.0:
        return screen_value(linear) / 255.0
    return linear ** (1 / 2.4)


# Blender writes a sun's strength either in lux, which is its own number times this
# (the exporter's "Lighting Mode: Standard"), or as its own number ("Unitless", "Raw").
LUX_PER_STRENGTH = 683.0


def sun_strength(intensity):
    """A sun's strength as Blender shows it, whichever way the exporter wrote it. No
    sun in a game is 30 times full brightness, and one of 30 lux would be a twentieth
    of full: a number above 30 is taken as lux."""
    return intensity / LUX_PER_STRENGTH if intensity > 30.0 else intensity


def fail(message):
    sys.exit(f"gltf2scene: {message}")


class Gltf:
    """A parsed .glb or .gltf file: the JSON document plus its binary buffers."""

    def __init__(self, path):
        data = open(path, "rb").read()
        self.folder = os.path.dirname(os.path.abspath(path))
        self.buffers = []
        if data[:4] == b"glTF":
            _, _, total = struct.unpack_from("<4sII", data)
            offset, embedded = 12, None
            while offset < total:
                length, kind = struct.unpack_from("<II", data, offset)
                chunk = data[offset + 8 : offset + 8 + length]
                if kind == 0x4E4F534A:  # "JSON"
                    self.doc = json.loads(chunk)
                elif kind == 0x004E4942:  # "BIN"
                    embedded = chunk
                offset += 8 + length
            for buffer in self.doc.get("buffers", []):
                self.buffers.append(self.external(buffer["uri"]) if "uri" in buffer else embedded)
        else:
            self.doc = json.loads(data)
            self.buffers = [self.external(b["uri"]) for b in self.doc.get("buffers", [])]

    def external(self, uri):
        if uri.startswith("data:"):
            import base64

            return base64.b64decode(uri.split(",", 1)[1])
        return open(os.path.join(self.folder, uri), "rb").read()

    def view(self, index):
        view = self.doc["bufferViews"][index]
        start = view.get("byteOffset", 0)
        return self.buffers[view["buffer"]][start : start + view["byteLength"]], view.get("byteStride")

    def accessor(self, index):
        """The values of an accessor as a list of tuples of floats or ints."""
        a = self.doc["accessors"][index]
        if "sparse" in a:
            fail("sparse accessors are not supported (in Blender, apply shape keys before exporting)")
        code, width = COMPONENT[a["componentType"]], WIDTH[a["type"]]
        data, stride = self.view(a["bufferView"])
        size = struct.calcsize("<" + code * width)
        stride = stride or size
        start = a.get("byteOffset", 0)
        rows = [struct.unpack_from("<" + code * width, data, start + i * stride) for i in range(a["count"])]
        if a.get("normalized") and code in FULL:
            rows = [tuple(max(v / FULL[code], -1.0) for v in row) for row in rows]
        return rows


def properties_of(node, notes, table=None):
    """An object's custom properties as (name, value) pairs: values are numbers or text.
    `table` is the game's list of properties, if it has one (tools/props.py): it says
    which lists of numbers are vectors and which names lose a collection's prefix."""
    out = []
    extras = node.get("extras")
    if not isinstance(extras, dict):
        return out
    kind = props.plain(extras.get(table.kind_property)) if table else None
    for key, value in extras.items():
        # `Event.<animation>.<name>` is an animation event, not a property of the object.
        if key.startswith("Event.") and key.count(".") >= 2:
            continue
        # The level-of-detail settings are for the converter (tools/lod.py), not the game;
        # so is the note of which collection an instance is a copy of.
        if key in lod.KEYS or key in lod.OTHER_KEYS or key == "InstanceOf":
            continue
        # A number, an on/off switch or text as it is. A property written as a small
        # table with one entry ({"speed": 2}) counts as that entry's value. A list of
        # numbers (a vector, a colour) is kept as text with spaces between, a list of
        # names with commas between, and a pointer to an object or a collection as
        # its name (crates/bevy_ps2/src/fields.rs has the rules).
        entry = table.entry(key, kind if isinstance(kind, str) else None) if table else None
        kept = props.stored(key, value, entry)
        if isinstance(kept, float):
            out.append(text(key) + struct.pack("<Bf", 0, kept))
        elif isinstance(kept, str):
            out.append(text(key) + struct.pack("<B", 1) + text(kept))
        else:
            notes.append(f"object '{node.get('name')}': property '{key}' is neither a number, text nor a list of them, left out")
    return out[:255]


def check_properties(nodes, order, table, stem, options):
    """Checks every object's custom properties against the game's list (tools/props.py,
    docs/workflow/checks.md). Prints a warning for each problem; a `Kind` the game
    does not have stops the build, unless `--unknown-kind=warn` was given."""
    names = {nodes[index].get("name", "") for index in order}
    errors = 0
    for index in order:
        node = nodes[index]
        for problem in props.check_object(node.get("extras"), table, names):
            stop = problem.level == "error" and options.get("unknown-kind", "fail") != "warn"
            errors += stop
            print(f"gltf2scene:   {'ERROR' if stop else 'warning'}: {stem}: object '{node.get('name')}': {problem.message}")
    if errors:
        fail(f"{stem}: {errors} object{'s name' if errors > 1 else ' names'} a kind the game does not have (see above). "
             "Fix the name in Blender, add the kind in the game, or build with unknown_kind = \"warn\" (docs/workflow/checks.md)")


def drop_instance_copies(doc, path, notes):
    """A collection instance in Blender (Add > Collection Instance) is exported as an
    empty with a whole copy of the collection's objects under it, and nothing that says
    which collection it was. So the empty says it itself, in a custom property: either
    `PropSpawn` (the game spawns that prop there) or `InstanceOf` with the collection's
    whole name (the Blender add-on writes both; so can a person). The copy is then left
    out: the empty's children that are named like the top-level objects of the
    collection's own file. Returns whether anything was dropped."""
    nodes = doc.get("nodes", [])
    dropped = False
    for node in nodes:
        extras = node.get("extras")
        if not isinstance(extras, dict) or not node.get("children"):
            continue
        whole = props.stored("InstanceOf", extras.get("InstanceOf"), None)
        prop = props.stored("PropSpawn", extras.get("PropSpawn"), None)
        if not isinstance(whole, str):
            if not isinstance(prop, str):
                continue
            whole = f"PROP_{prop}"
        tops = top_names(path, whole)
        if tops is None:
            notes.append(f"object '{node.get('name')}': {whole} was not found beside this file, so the objects under it are kept as they are")
            continue
        kept = [child for child in node["children"] if nodes[child].get("name") not in tops]
        if len(kept) != len(node["children"]):
            dropped = True
            node["children"] = kept
            if not kept:
                del node["children"]
    return dropped


def top_names(path, collection):
    """The names of the top-level objects of a prop or character collection, read from
    its exported file: in its folder beside this file's folder, or in this file's own."""
    here = os.path.dirname(os.path.abspath(path))
    home = "characters" if collection.startswith("CH_") else "props"
    for folder in (os.path.join(os.path.dirname(here), home), here):
        for ending in (".glb", ".gltf"):
            file = os.path.join(folder, collection + ending)
            if os.path.isfile(file):
                doc = Gltf(file).doc
                nodes = doc.get("nodes", [])
                scene = doc.get("scenes", [{}])[doc.get("scene", 0)] if doc.get("scenes") else {}
                children = {child for node in nodes for child in node.get("children", [])}
                roots = scene.get("nodes", [i for i in range(len(nodes)) if i not in children])
                return {nodes[index].get("name") for index in roots}
    return None


def in_scene(doc):
    """The numbers of the objects of the exported scene."""
    nodes = doc.get("nodes", [])
    children = {child for node in nodes for child in node.get("children", [])}
    scene = doc.get("scenes", [{}])[doc.get("scene", 0)] if doc.get("scenes") else {}
    todo = list(scene.get("nodes", [i for i in range(len(nodes)) if i not in children]))
    found = set()
    while todo:
        number = todo.pop()
        found.add(number)
        todo += nodes[number].get("children", [])
    return found


def drop_armatures(doc, present):
    """Leaves out the armatures of a dropped copy (a character placed in a level as a
    collection instance), and the animation events its objects declare. An armature with
    only some of its bones gone stays, for the converter to refuse."""
    nodes = doc.get("nodes", [])
    number, kept = {}, []
    for index, skin in enumerate(doc.get("skins", [])):
        if any(joint in present for joint in skin["joints"]):
            number[index] = len(kept)
            kept.append(skin)
    if "skins" in doc:
        doc["skins"] = kept
    for index, node in enumerate(nodes):
        if index not in present:
            node.pop("extras", None)
            node.pop("skin", None)
        elif "skin" in node:
            node["skin"] = number[node["skin"]]


def used_by_scene(doc):
    """The meshes and materials that the objects of the exported scene use. (Asked once
    copies have been dropped, so what only they had goes too.)"""
    nodes, present = doc.get("nodes", []), in_scene(doc)
    drop_armatures(doc, present)
    meshes, materials = set(), set()
    for node in (nodes[number] for number in present):
        if "mesh" in node:
            meshes.add(node["mesh"])
    for mesh in meshes:
        for primitive in doc["meshes"][mesh]["primitives"]:
            if "material" in primitive:
                materials.add(primitive["material"])
    return meshes, materials


def events_of(name, extras, number, duration, notes):
    """The events of one animation among some custom properties: a property that is a
    number, or a list of numbers, is an event by the property's name at those times, in
    seconds from the start of the animation. `number` is the animation's."""
    out = []
    for key, value in extras.items():
        times = value if isinstance(value, list) else [value]
        if not times or any(isinstance(t, bool) or not isinstance(t, (int, float)) for t in times):
            notes.append(f"animation '{name}': event '{key}' is not a time or a list of times, left out")
            continue
        for time in times:
            if time < 0 or time > duration:
                notes.append(
                    f"animation '{name}': event '{key}' at {time:g} s is outside "
                    f"the animation (0 to {duration:g} s) and will never be sent"
                )
            out.append(struct.pack("<Hf", number, float(time)) + text(key))
    return out


def object_events(nodes):
    """The animation events written as custom properties of objects,
    `Event.<animation>.<name>`: for each animation's name, its events and their times."""
    found = {}
    for node in nodes:
        extras = node.get("extras")
        for key, value in extras.items() if isinstance(extras, dict) else []:
            if key.startswith("Event.") and key.count(".") >= 2:
                # The animation's own name may have dots in it (`Walk.001`).
                animation, event = key[len("Event.") :].rsplit(".", 1)
                found.setdefault(animation, {})[event] = value
    return found


def load_picture(gltf, image_index):
    """One of the file's pictures, as a Pillow picture in RGBA."""
    try:
        from PIL import Image
    except ImportError:
        fail("Pillow is not installed (pip install -r requirements.txt); it is needed to convert textures")
    image = gltf.doc["images"][image_index]
    if "bufferView" in image:
        raw = gltf.view(image["bufferView"])[0]
    else:
        raw = gltf.external(image["uri"])
    return Image.open(io.BytesIO(raw)).convert("RGBA")


# An image called so in Blender (`SHARED_grass`) is one file, `shared/grass.qoi`, whichever
# scenes have it: the tiles of a world then keep it in video memory once.
SHARED = "SHARED_"


def convert_texture(gltf, image_index, max_size, out_folder, name):
    """Writes one picture as QOI: sides rounded to powers of two, at most 256 colours."""
    from PIL import Image

    picture = load_picture(gltf, image_index)

    def side(n):
        power = 1 << max(2, round(math.log2(max(n, 1))))
        return min(power, max_size)

    size = (side(picture.width), side(picture.height))
    if size != picture.size:
        picture = picture.resize(size, Image.LANCZOS)
    if len(set(picture.getdata())) > 256:
        picture = picture.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGBA")
    data = qoi.encode(picture.width, picture.height, list(picture.getdata()))
    path = os.path.join(out_folder, name)
    if os.path.basename(out_folder) == "shared" and os.path.exists(path) and open(path, "rb").read() != data:
        print(f"gltf2scene:   WARNING: two different pictures are called {SHARED}{name[:-4]}; the last one is kept")
    open(path, "wb").write(data)
    return picture.size


def coarser_name(name):
    """For `Tree_LOD2`: ("Tree", 2), as the engine reads it (crates/bevy_ps2/src/lod.rs),
    without its limit on how many; None for any other name."""
    base, mark, level = name.rpartition("_LOD")
    if mark and base and level.isdigit() and int(level) >= 1 and level == str(int(level)):
        return base, int(level)
    return None


def automatic_lods(nodes, parent_of, roots, read, variant, material_info, texture_files, stem, prefix, max_size, options, notes):
    """The automatic levels of detail (tools/lod.py, docs/lod.md): simplifies the meshes
    in `read` that are over their budget, and adds an object `<name>_LOD<k>` with its
    mesh for each coarser version asked for, exactly as one made by hand would be: beside
    the object (the same parent, place, turn and size), with a custom property
    `LodDistance`. `nodes`, `roots` and `read` are changed in place. Versions made by hand
    win: an object with any `_LOD` object of its own is not simplified, and only the
    levels it lacks are made. Returns the lines for the report, one table per object."""
    if stem.startswith("COL_"):
        return []
    settings_path = options.get("lod-settings")
    settings = lod.Settings(stem, prefix, settings_path, notes)
    cache = options.get("lod-cache")
    names = {}
    for index, node in enumerate(nodes):
        names.setdefault(node.get("name", ""), index)
    made_by_hand = {}
    for name in names:
        found = coarser_name(name)
        if found and found[0] in names:
            made_by_hand.setdefault(found[0], set()).add(found[1])
    report, done, original = [], {}, len(nodes)
    for index in range(original):
        node = nodes[index]
        name = node.get("name", "")
        if "mesh" not in node or not name or not read[node["mesh"]]:
            continue
        found = coarser_name(name)
        if found and found[0] in names:
            continue  # a version made by hand: kept as it is
        own = settings.of(node.get("extras"), name, notes)
        if own["NoAutoLod"]:
            continue
        hand = made_by_hand.get(name, set())
        mesh = node["mesh"]
        if mesh in done:
            levels = done[mesh]
        else:
            levels = simplify_mesh(name, read, mesh, own, hand, variant, material_info, texture_files, max_size, cache, notes, report)
            done[mesh] = levels
        # The objects of the coarser versions, after the object among its parent's children.
        siblings = nodes[parent_of[index]]["children"] if index in parent_of else roots
        if index not in siblings:
            continue  # not in the exported scene: not written at all
        at = siblings.index(index) + 1
        for level, coarser, distance in levels:
            entry = {"name": f"{name}_LOD{level}", "mesh": coarser, "extras": {"LodDistance": distance}}
            for key in ("translation", "rotation", "scale", "skin"):
                if key in node:
                    entry[key] = node[key]
            nodes.append(entry)
            if index in parent_of:
                parent_of[len(nodes) - 1] = parent_of[index]
            siblings.insert(at, len(nodes) - 1)
            at += 1
        if any(level > 31 for level, _, _ in levels):
            notes.append(f"object '{name}': the engine's Lod reads up to _LOD31 from names; the versions after it are drawn as objects of their own")
    return report


def draw_cell(value, where, notes):
    """A `DrawCell` setting as metres, or None for one that is not a number."""
    if isinstance(value, bool) or not isinstance(value, (int, float)) or value < 0:
        notes.append(f"{where}: 'DrawCell' must be a number of metres (0 for none), left out")
        return None
    return float(value)


def file_draw_cell(stem, prefix, options, notes):
    """The piece size of a file's objects that say nothing themselves: `--draw-cell`,
    else the game's settings file (`[default]`, then the folder's table, then the
    file's; a later one wins), else 0."""
    cell = 0.0
    path = options.get("lod-settings")
    if path and os.path.isfile(path):
        tables = lod.read_toml(path)
        for table in ("default", lod.kind_of(stem, prefix), stem):
            if table and isinstance(tables.get(table), dict) and "DrawCell" in tables[table]:
                found = draw_cell(tables[table]["DrawCell"], f"{os.path.basename(path)} [{table}]", notes)
                cell = cell if found is None else found
    if "draw-cell" in options:
        try:
            cell = max(0.0, float(options["draw-cell"]))
        except ValueError:
            fail(f"--draw-cell={options['draw-cell']}: not a number of metres")
    return cell


def cut_part(part, cell):
    """One mesh part cut over a grid of `cell` metres across x and z (the mesh's own
    axes): each triangle goes, whole, to the square its middle is in. Returns the
    pieces in the order of their squares; each has only the corners it uses, with their
    normals, texture coordinates and colours as they were. Nothing is cut through: a
    triangle on a line between two squares is in one of them and reaches into the other.
    A part that fits in one square (no wider or deeper than `cell`) is returned as it is."""
    columns, indices = part["columns"], part["indices"]
    positions = columns[0]
    # A mesh no larger than one square stays whole, wherever the grid's lines fall: a
    # crate standing on a line is not cut in four.
    used = [positions[i] for i in set(indices)]
    if not used or all(max(p[axis] for p in used) - min(p[axis] for p in used) <= cell for axis in (0, 2)):
        return [part]
    squares = {}
    for start in range(0, len(indices), 3):
        corners = indices[start : start + 3]
        x = sum(positions[i][0] for i in corners) / 3.0
        z = sum(positions[i][2] for i in corners) / 3.0
        squares.setdefault((math.floor(x / cell), math.floor(z / cell)), []).extend(corners)
    if len(squares) < 2:
        return [part]
    pieces = []
    for square in sorted(squares):
        new_number, kept, piece_indices = {}, [], []
        for index in squares[square]:
            if index not in new_number:
                new_number[index] = len(kept)
                kept.append(index)
            piece_indices.append(new_number[index])
        pieces.append(dict(part, columns=[[column[i] for i in kept] if column else [] for column in columns], indices=piece_indices))
    return pieces


def cut_into_pieces(doc, nodes, read, stem, prefix, options, notes):
    """The pieces for the draw distance: cuts the mesh of every object whose `DrawCell`
    setting is over 0 (see cut_part); `read` is changed in place, and each piece is then
    written as a mesh of its own, which the engine draws or leaves out by itself.
    Left whole, with a note: a mesh bent by an armature, an animated object, and an
    object with levels of detail (each version would need the same pieces). Returns the
    report: (object, cell, triangles of each piece)."""
    if stem.startswith("COL_"):
        return []
    default = file_draw_cell(stem, prefix, options, notes)
    animated = {channel["target"].get("node") for animation in doc.get("animations", []) for channel in animation["channels"]}
    names = {node.get("name", "") for node in nodes}
    asked = {}
    for index, node in enumerate(nodes):
        if "mesh" not in node:
            continue
        name = node.get("name", "")
        cell = default
        extras = node.get("extras")
        if isinstance(extras, dict) and "DrawCell" in extras:
            found = draw_cell(extras["DrawCell"], f"object '{name}'", notes)
            cell = cell if found is None else found
        if cell <= 0:
            continue
        coarser = coarser_name(name)
        if "skin" in node or any(part["columns"][4] for part in read[node["mesh"]]):
            why = "it is bent by an armature"
        elif index in animated:
            why = "it is animated"
        elif (coarser and coarser[0] in names) or f"{name}_LOD1" in names:
            why = "it has levels of detail"
        else:
            why = None
        if why:
            # (Only worth a word where somebody asked for this object by name.)
            if isinstance(extras, dict) and "DrawCell" in extras:
                notes.append(f"object '{name}': not cut into pieces (DrawCell), as {why}")
            continue
        known = asked.setdefault(node["mesh"], (cell, name))
        if known[0] != cell:
            notes.append(f"object '{name}' shares its mesh with '{known[1]}': cut by that object's DrawCell of {known[0]:g} m")
    report = []
    for mesh, (cell, name) in asked.items():
        pieces = [piece for part in read[mesh] for piece in cut_part(part, cell)]
        if len(pieces) > len(read[mesh]):
            read[mesh] = pieces
            report.append((name, cell, [len(piece["indices"]) // 3 for piece in pieces]))
    return report


def describe_pieces(report):
    lines = []
    for name, cell, triangles in report:
        lines.append(
            f"pieces '{name}': {sum(triangles):,} triangles in {len(triangles)} pieces of {cell:g} m "
            f"({min(triangles)} to {max(triangles)} triangles a piece, {sum(triangles) / len(triangles):.0f} on average)"
        )
    return lines


def simplify_mesh(name, read, mesh, own, hand, variant, material_info, texture_files, max_size, cache, notes, report):
    """Makes the top version and the coarser versions of one glTF mesh (see
    automatic_lods). Returns [(level, mesh number, distance)] of the versions added."""
    parts = read[mesh]
    source = sum(len(part["indices"]) // 3 for part in parts)
    # Hand-made versions win: then the object itself is not simplified either.
    top = source if hand else lod.target(own["LodTopTriangles"], source)
    top_side = int(own["LodTopTexture"]) or max_size
    top_materials = [variant(part["material"], top_side, 255) for part in parts]
    sides = [max(texture_files[material_info[m][1]][1]) for m in top_materials if material_info[m][1] >= 0]
    ladder = lod.expand(own, max(sides) if sides else top_side)
    wanted = [(k + 1, rung) for k, rung in enumerate(ladder) if k + 1 not in hand]
    if top == source and not wanted and top_materials == [part["material"] for part in parts]:
        return []
    goals = [lod.target(rung[0], top) for _, rung in wanted]
    # Each part (a material of the object) gets its share of every target.
    results = []
    for part in parts:
        count = len(part["indices"]) // 3
        share = lambda total: max(min(lod.FEWEST, count), int(round(total * count / source))) if source else 0
        targets = [min(count, share(top))] + [min(count, share(goal)) for goal in goals]
        if all(t >= count for t in targets):
            results.append([part["indices"]] * len(targets))
            continue
        positions, _, _, _, weights = part["columns"]
        results.append(lod.cached_simplify(positions, part["indices"], targets, weights or None, cache))

    def made(kept, part, material):
        columns, indices = lod.compact(kept, part["columns"])
        return {"name": part["name"], "columns": columns, "indices": indices, "material": material}

    read[mesh] = [made(r[0], part, m) for r, part, m in zip(results, parts, top_materials)]
    added, before = [], sum(len(part["indices"]) // 3 for part in read[mesh])
    for step, (level, (_, side, colours, distance)) in enumerate(wanted):
        version = [made(r[step + 1], part, variant(m, side, colours) if side else m) for r, part, m in zip(results, parts, top_materials)]
        count = sum(len(part["indices"]) // 3 for part in version)
        if count >= before:
            # A version no smaller than the one before costs memory and saves nothing.
            notes.append(
                f"object '{name}': _LOD{level} and after not made: it cannot go below {before} triangles "
                "without tearing a seam or an edge (a flat-shaded model's every sharp edge is a seam)"
            )
            break
        before = count
        read.append(version)
        added.append((level, len(read) - 1, distance))
    budget = lod.target(own["LodTopTriangles"], source)
    report.append((name, source, parts, top, budget, mesh, [(level, number, goals[i], distance) for i, (level, number, distance) in enumerate(added)], sorted(hand)))
    return added


def text(s):
    raw = s.encode("utf-8")[:255]
    return struct.pack("<B", len(raw)) + raw


def convert(path, out_folder, max_size=256, prefix="", options=None):
    gltf = Gltf(path)
    doc = gltf.doc
    stem = os.path.splitext(os.path.basename(path))[0]
    notes = []
    options = options or {}
    # The game's list of properties and kinds, if it has one.
    table = props.Table.load(options["properties"]) if os.path.isfile(options.get("properties") or "") else None
    # Copies of props under collection instances are left out, and with them the meshes
    # and materials that nothing else uses.
    used = used_by_scene(doc) if drop_instance_copies(doc, path, notes) else None

    # Textures: only the ones a material uses as its base colour.
    texture_files, texture_of_image, texture_wrap = [], {}, []
    materials_out = []
    # For the smaller textures of the automatic levels of detail: each material's
    # (colour, texture, flags, cutoff), and each texture's picture and repeat.
    material_info, texture_source = [], []
    for number, material in enumerate(doc.get("materials", [])):
        if used and number not in used[1]:
            # (Kept as an entry, so that the others keep their numbers.)
            materials_out.append(struct.pack("<4BhBB", 255, 255, 255, 255, -1, 0, 128))
            material_info.append(([255, 255, 255, 255], -1, 0, 128))
            continue
        pbr = material.get("pbrMetallicRoughness", {})
        color = pbr.get("baseColorFactor", [1, 1, 1, 1])
        picture = pbr.get("baseColorTexture")
        unlit = "KHR_materials_unlit" in material.get("extensions", {})
        # An Emission shader in Blender arrives as a black surface that gives off light
        # of its own: the colour and texture are in the "emissive" entries. That is a
        # baked material: shown as it is, whatever the lights do.
        glow = material.get("emissiveFactor", [0, 0, 0])
        if max(glow) > 0 and max(color[:3]) == 0 and picture is None:
            strength = material.get("extensions", {}).get("KHR_materials_emissive_strength", {})
            strength = strength.get("emissiveStrength", 1.0)
            color = [min(1.0, c * strength) for c in glow] + [color[3]]
            picture = material.get("emissiveTexture")
            unlit = True
        texture = -1
        if picture is not None:
            entry = doc["textures"][picture["index"]]
            source = entry.get("source")
            if source is None:
                notes.append(f"material '{material.get('name')}': texture has no plain image, skipped")
            else:
                sampler = doc.get("samplers", [{}])[entry["sampler"]] if "sampler" in entry else {}
                repeat = sampler.get("wrapS", 10497) != 33071 or sampler.get("wrapT", 10497) != 33071
                key = (source, repeat)
                if key not in texture_of_image:
                    name = f"{stem}.{len(texture_files)}.qoi"
                    folder, place = out_folder, prefix + name
                    called = (doc["images"][source].get("name") or "").split(".")[0]
                    if called.startswith(SHARED) and len(called) > len(SHARED):
                        # One file for every scene that has it, beside the scenes' folders.
                        name = called[len(SHARED):] + ".qoi"
                        folder = os.path.join(out_folder, *[".."] * prefix.count("/"), "shared")
                        os.makedirs(folder, exist_ok=True)
                        place = "shared/" + name
                    size = convert_texture(gltf, source, max_size, folder, name)
                    texture_of_image[key] = len(texture_files)
                    texture_files.append((place, size))
                    texture_wrap.append(repeat)
                    texture_source.append(key)
                texture = texture_of_image[key]
        for unused in ("normalTexture", "occlusionTexture", "emissiveTexture"):
            if unused in material and not (unlit and unused == "emissiveTexture"):
                notes.append(f"material '{material.get('name')}': {unused} left out")
        mode = {"OPAQUE": 0, "MASK": 1, "BLEND": 2}[material.get("alphaMode", "OPAQUE")]
        flags = (
            (1 if unlit else 0)
            | (2 if material.get("doubleSided") else 0)
            | mode << 2
        )
        cutoff = int(material.get("alphaCutoff", 0.5) * 255 + 0.5)
        # Colour as the screen needs it; opacity is not a colour and stays as it is.
        rgba = [screen_value(c) for c in color[:3]] + [min(255, max(0, int(color[3] * 255 + 0.5)))]
        materials_out.append(struct.pack("<4BhBB", *rgba, texture, flags, cutoff))
        material_info.append((rgba, texture, flags, cutoff))
    # Primitives without a material get plain white.
    default_material = None

    # Meshes, read first: the automatic levels of detail may simplify them and add
    # coarser versions before they are written. Each glTF primitive becomes one mesh; a
    # glTF mesh is a run of them.
    read = []
    for number, mesh in enumerate(doc.get("meshes", [])):
        parts = []
        for primitive in mesh["primitives"] if not used or number in used[0] else []:
            if primitive.get("mode", 4) != 4:
                notes.append(f"mesh '{mesh.get('name')}': a part that is not triangles was left out")
                continue
            attributes = primitive["attributes"]
            positions = gltf.accessor(attributes["POSITION"])
            normals = gltf.accessor(attributes["NORMAL"]) if "NORMAL" in attributes else []
            uvs = gltf.accessor(attributes["TEXCOORD_0"]) if "TEXCOORD_0" in attributes else []
            colors = gltf.accessor(attributes["COLOR_0"]) if "COLOR_0" in attributes else []
            # Bones: of the (up to four) bones that pull on a corner, the two strongest are
            # kept, as (bone, bone, share of the first out of 255).
            weights = []
            if "JOINTS_0" in attributes and "WEIGHTS_0" in attributes:
                for joints, shares in zip(gltf.accessor(attributes["JOINTS_0"]), gltf.accessor(attributes["WEIGHTS_0"])):
                    ranked = sorted(zip(shares, joints), reverse=True)[:2]
                    (w0, j0), (w1, j1) = ranked[0], ranked[1] if len(ranked) > 1 else (0.0, ranked[0][1])
                    if max(j0, j1) > 255:
                        fail(f"mesh '{mesh.get('name')}': more than 256 bones in one armature")
                    total = (w0 + w1) or 1.0
                    weights.append((int(j0), int(j1), int(w0 / total * 255 + 0.5)))
            if "indices" in primitive:
                indices = [row[0] for row in gltf.accessor(primitive["indices"])]
            else:
                indices = list(range(len(positions)))
            indices = indices[: len(indices) // 3 * 3]
            if "material" in primitive:
                material = primitive["material"]
            else:
                if default_material is None:
                    default_material = len(materials_out)
                    materials_out.append(struct.pack("<4BhBB", 255, 255, 255, 255, -1, 0, 128))
                    material_info.append(((255, 255, 255, 255), -1, 0, 128))
                material = default_material
            parts.append(
                {
                    "name": mesh.get("name"),
                    "columns": [positions, normals, uvs, colors, weights],
                    "indices": indices,
                    "material": material,
                }
            )
        read.append(parts)

    # Nodes, in an order where every parent comes before its children. (A copy: the
    # automatic levels of detail add objects.)
    nodes = [dict(node, children=list(node["children"])) if "children" in node else dict(node) for node in doc.get("nodes", [])]
    parent_of = {}
    for index, node in enumerate(nodes):
        for child in node.get("children", []):
            parent_of[child] = index
    scene = doc.get("scenes", [{}])[doc.get("scene", 0)] if doc.get("scenes") else {}
    roots = list(scene.get("nodes", [i for i in range(len(nodes)) if i not in parent_of]))

    def variant(material, longest, colours):
        """`material` with its texture made no larger than `longest` on its longer side and
        no more than `colours` colours (the material itself if that changes nothing)."""
        rgba, texture, flags, cutoff = material_info[material]
        if texture < 0:
            return material
        width, height = texture_files[texture][1]
        size = lod.scaled_side(width, height, longest if longest > 0 else max(width, height))
        if size == (width, height) and colours >= 255:
            return material
        key = (material, size, colours)
        if key not in variants:
            source, repeat = texture_source[texture]
            picture_key = (source, repeat, size, colours)
            if picture_key not in variant_textures:
                if source not in pictures:
                    pictures[source] = load_picture(gltf, source)
                small = lod.shrink_picture(pictures[source], size, colours)
                name = f"{stem}.{len(texture_files)}.qoi"
                pixels = small.tobytes()
                rows = [tuple(pixels[i : i + 4]) for i in range(0, len(pixels), 4)]
                open(os.path.join(out_folder, name), "wb").write(qoi.encode(small.width, small.height, rows))
                variant_textures[picture_key] = len(texture_files)
                texture_files.append((prefix + name, size))
                texture_wrap.append(repeat)
                texture_source.append((source, repeat))
            number = variant_textures[picture_key]
            variants[key] = len(materials_out)
            materials_out.append(struct.pack("<4BhBB", *rgba, number, flags, cutoff))
            material_info.append((rgba, number, flags, cutoff))
        return variants[key]

    variants, variant_textures, pictures = {}, {}, {}
    lod_report = automatic_lods(
        nodes, parent_of, roots, read, variant, material_info, texture_files, stem, prefix, max_size, options, notes
    )

    piece_report = cut_into_pieces(doc, nodes, read, stem, prefix, options, notes)

    meshes_out, mesh_runs = [], []
    # Each glTF mesh's corners and triangles, for the collision grid of a COL_ file.
    geometry = []
    triangles_total = 0
    for parts in read:
        first = len(meshes_out)
        geometry.append([])
        for part in parts:
            positions, normals, uvs, colors, weights = part["columns"]
            indices, material = part["indices"], part["material"]
            if len(positions) > 65535:
                fail(f"mesh '{part['name']}' has {len(positions)} corners; 65535 at most. Split it in Blender.")
            radius = max((math.sqrt(x * x + y * y + z * z) for x, y, z in positions), default=0.0)
            has = (1 if normals else 0) | (2 if uvs else 0) | (4 if colors else 0) | (8 if weights else 0)
            out = struct.pack("<HHHBBf", material, len(positions), len(indices) // 3, has, 0, radius)
            out += b"".join(struct.pack("<3f", *p) for p in positions)
            out += b"".join(struct.pack("<3f", *n) for n in normals)
            out += b"".join(struct.pack("<2f", *t) for t in uvs)
            for c in colors:
                alpha = c[3] if len(c) > 3 else 1.0
                out += struct.pack("<4B", *(screen_value(v) for v in c[:3]), min(255, max(0, int(alpha * 255 + 0.5))))
            out += b"".join(struct.pack("<4B", j0, j1, w0, 0) for j0, j1, w0 in weights)
            out += struct.pack(f"<{len(indices)}H", *indices)
            meshes_out.append(out)
            geometry[-1].append((positions, indices))
            triangles_total += len(indices) // 3
        mesh_runs.append((first, len(meshes_out) - first))

    order, new_index = [], {}

    def visit(index):
        new_index[index] = len(order)
        order.append(index)
        for child in nodes[index].get("children", []):
            visit(child)

    for root in roots:
        visit(root)

    if table:
        check_properties(nodes, order, table, stem, options)
    lights = doc.get("extensions", {}).get("KHR_lights_punctual", {}).get("lights", [])
    nodes_out = []
    for index in order:
        node = nodes[index]
        if "matrix" in node:
            fail(f"object '{node.get('name')}' uses a raw matrix; export from Blender with TRS transforms")
        kind, extra, first, count = 0, (0.0, 0.0, 0.0, 0.0), 0, 0
        if "mesh" in node:
            kind = 1
            first, count = mesh_runs[node["mesh"]]
        if "camera" in node:
            camera = doc["cameras"][node["camera"]]
            if camera["type"] == "perspective":
                lens = camera["perspective"]
                kind = 2
                extra = (lens["yfov"], lens.get("znear", 0.1), lens.get("zfar", 100.0), 0.0)
            else:
                notes.append(f"camera '{node.get('name')}': only perspective cameras are carried over")
        light = node.get("extensions", {}).get("KHR_lights_punctual", {}).get("light")
        if light is not None:
            entry = lights[light]
            kind = 3 if entry["type"] == "directional" else 4
            if kind == 3:
                # Colour as the screen needs it, and strength with 1.0 as full brightness.
                colour = entry.get("color", [1, 1, 1])
                strength = sun_strength(entry.get("intensity", LUX_PER_STRENGTH))
                extra = (*(light_value(c) for c in colour), light_value(strength))
            else:
                extra = (*entry.get("color", [1, 1, 1]), entry.get("intensity", 1.0))
                notes.append(f"light '{node.get('name')}': only sun lights are used; this one is carried over as an empty")
        # Which armature bends this object's mesh: its number plus one, 0 for none.
        skin = node["skin"] + 1 if "skin" in node and "mesh" in node else 0
        if skin > 255:
            fail("more than 255 armatures in one file")
        out = text(node.get("name", ""))
        out += struct.pack("<hHHBB", new_index.get(parent_of.get(index, -1), -1), first, count, kind, skin)
        out += struct.pack(
            "<3f4f3f4f",
            *node.get("translation", [0, 0, 0]),
            *node.get("rotation", [0, 0, 0, 1]),
            *node.get("scale", [1, 1, 1]),
            *extra,
        )
        properties = properties_of(node, notes, table)
        out += struct.pack("<B", len(properties)) + b"".join(properties)
        nodes_out.append(out)

    # Animations: for each animated object, its keyframes for position, rotation and scale.
    animations_out, events_out = [], []
    declared = object_events(nodes)
    for animation in doc.get("animations", []):
        channels, duration = [], 0.0
        for channel in animation["channels"]:
            target = channel["target"]
            if target.get("node") not in new_index or target["path"] not in ("translation", "rotation", "scale"):
                if target["path"] == "weights":
                    notes.append(f"animation '{animation.get('name')}': shape keys left out")
                continue
            sampler = animation["samplers"][channel["sampler"]]
            times = [row[0] for row in gltf.accessor(sampler["input"])]
            values = gltf.accessor(sampler["output"])
            mode = sampler.get("interpolation", "LINEAR")
            if mode == "CUBICSPLINE":
                values = values[1::3]  # keep the key values, drop the tangents
                notes.append(f"animation '{animation.get('name')}': curves are played as straight lines")
            if len(times) > 65535:
                fail(f"animation '{animation.get('name')}' has more than 65535 keys on one object")
            path = ("translation", "rotation", "scale").index(target["path"])
            out = struct.pack("<HBBH", new_index[target["node"]], path, 1 if mode == "STEP" else 0, len(times))
            out += struct.pack(f"<{len(times)}f", *times)
            out += b"".join(struct.pack(f"<{len(v)}f", *v) for v in values)
            channels.append(out)
            duration = max(duration, times[-1] if times else 0.0)
        if channels:
            name = animation.get("name", "")
            extras = animation.get("extras")
            for events in (extras if isinstance(extras, dict) else {}, declared.pop(name, {})):
                events_out += events_of(name, events, len(animations_out), duration, notes)
            animations_out.append(
                text(animation.get("name", "")) + struct.pack("<fH", duration, len(channels)) + b"".join(channels)
            )

    for name in declared:
        notes.append(f"events for an animation '{name}', which is not in this file, left out")

    # Armatures: for each bone, its object and the matrix that takes a corner from the
    # mesh's rest pose into that bone's own space (16 numbers, column by column).
    skins_out = []
    for skin in doc.get("skins", []):
        joints = skin["joints"]
        if any(joint not in new_index for joint in joints):
            fail(f"armature '{skin.get('name')}': a bone is outside the exported scene")
        if "inverseBindMatrices" in skin:
            matrices = gltf.accessor(skin["inverseBindMatrices"])
        else:
            matrices = [(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)] * len(joints)
        entry = struct.pack("<H", len(joints))
        for joint, matrix in zip(joints, matrices):
            entry += struct.pack("<H16f", new_index[joint], *matrix)
        skins_out.append(entry)

    out = struct.pack(
        "<4s7H",
        b"P2SC",
        VERSION,
        len(texture_files),
        len(materials_out),
        len(meshes_out),
        len(nodes_out),
        len(animations_out),
        len(skins_out),
    )
    for (name, _), repeat in zip(texture_files, texture_wrap):
        out += text(name) + struct.pack("<B", 1 if repeat else 0)
    out += b"".join(materials_out) + b"".join(meshes_out) + b"".join(nodes_out) + b"".join(animations_out)
    out += b"".join(skins_out)
    # Events come last, and only in a file that has any: a file without them is the
    # same as before there were events.
    grid = ledges = None
    if stem.startswith("COL_"):
        owners = []
        triangles = world_triangles(nodes, order, parent_of, geometry, owners)
        grid = collision_grid(triangles)
        marks = [ledge_mark(nodes[owner]) for owner in owners]
        ledges = find_ledges(triangles, marks, ledge_rules(options))
    if events_out or grid:
        out += struct.pack("<H", len(events_out)) + b"".join(events_out)
    # A COL_ file ends with the lookup cell its triangles want (see collision_grid).
    if grid:
        out += b"CELL" + struct.pack("<2f3Hf3Hf", grid["cell"], grid["median"], *grid["chosen"], *grid["fixed"])
        # Then, if there are any, its grab points (see find_ledges). Older readers stop
        # before them.
        if ledges:
            out += ledge_block(ledges)

    target = os.path.join(out_folder, stem + ".scn")
    open(target, "wb").write(out)
    texture_bytes = sum(w * h + 1024 for _, (w, h) in texture_files)
    print(
        f"gltf2scene: {target}: {len(nodes_out)} objects, {len(meshes_out)} meshes, {triangles_total} triangles, "
        f"{len(texture_files)} textures ({texture_bytes // 1024} KB of video memory), "
        f"{len(animations_out)} animations, {len(skins_out)} armatures, "
        + (f"{len(events_out)} animation events, " if events_out else "")
        + f"{len(out)} bytes"
    )
    if grid:
        print(f"gltf2scene:   ledges: {describe_ledges(ledges)}")
        print(
            f"gltf2scene:   collision: lookup cell {grid['cell']:g} m (triangles {grid['median']:.2f} m across, "
            f"the middle size); {describe_grid(grid['chosen'], grid['cell'])}; at the usual 4 m, "
            f"{describe_grid(grid['fixed'], 4.0)}"
        )
        if grid["grown"]:
            cell = grid["grown"]
            print(
                f"gltf2scene:   WARNING: the collision is {grid['widest']:.0f} m across, more than the grid's "
                f"64 cells of 8 m (512 m). The engine makes the cells {cell:.1f} m to cover it: "
                f"{describe_grid(grid_of(triangles, cell), cell)}. Every question then tries that many "
                "triangles: cut the level into tiles of 512 m or less (one COL_ collection each)."
            )
    for line in describe_lods(lod_report, read, mesh_runs, meshes_out, material_info, texture_files, texture_source, gltf):
        print(f"gltf2scene:   {line}")
    for line in describe_pieces(piece_report):
        print(f"gltf2scene:   {line}")
    for note in sorted(set(notes)):
        print(f"gltf2scene:   note: {note}")
    return target


def describe_lods(report, read, mesh_runs, meshes_out, material_info, texture_files, texture_source, gltf):
    """The report of the automatic levels of detail: for each object, its source and each
    version's triangles, texture, bytes and distance; a warning for a version over its
    target (more than a tenth over: the simplifier stops where going on would break a
    seam, an open edge or turn a triangle over)."""
    lines = []
    for name, source, parts, top, budget, mesh, levels, hand in report:
        sources = sorted({texture_source[material_info[p["material"]][1]] for p in parts if material_info[p["material"]][1] >= 0})
        pictures = ", ".join("x".join(map(str, load_picture(gltf, s).size)) for s, _ in sources) or "no texture"
        lines.append(f"level of detail '{name}': source {source:,} triangles, {pictures}" + (f"; made by hand: {', '.join(f'_LOD{k}' for k in hand)}" if hand else ""))

        def row(label, number, goal, where):
            first, count = mesh_runs[number]
            triangles = sum(len(part["indices"]) // 3 for part in read[number])
            size = sum(len(meshes_out[i]) for i in range(first, first + count))
            textures = sorted({texture_files[material_info[p["material"]][1]][1] for p in read[number] if material_info[p["material"]][1] >= 0})
            texture = ", ".join(f"{w}x{h}" for w, h in textures) or "-"
            lines.append(f"  {label:<6} {triangles:>7,} triangles (target {goal:,})  texture {texture:<9}  {size:>9,} bytes  {where}")
            if triangles > goal * 1.1 + 2:
                lines.append(f"  warning: {name}{'' if label == 'top' else label}: {triangles:,} triangles, over its target of {goal:,}")

        row("top", mesh, top, "up close")
        if hand and source > budget:
            lines.append(f"  warning: {name}: {source:,} triangles, over the budget of {budget:,}; not simplified, as it has versions made by hand")
        for level, number, goal, distance in levels:
            row(f"_LOD{level}", number, goal, f"from {distance:g} m")
    return lines


def trs_matrix(node):
    """An object's own transform as a 4x4 matrix (rows of columns: m[row][column])."""
    x, y, z, w = node.get("rotation", [0, 0, 0, 1])
    sx, sy, sz = node.get("scale", [1, 1, 1])
    tx, ty, tz = node.get("translation", [0, 0, 0])
    rotation = [
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ]
    return [
        [rotation[0][0] * sx, rotation[0][1] * sy, rotation[0][2] * sz, tx],
        [rotation[1][0] * sx, rotation[1][1] * sy, rotation[1][2] * sz, ty],
        [rotation[2][0] * sx, rotation[2][1] * sy, rotation[2][2] * sz, tz],
        [0.0, 0.0, 0.0, 1.0],
    ]


def multiply(a, b):
    return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]


def world_triangles(nodes, order, parent_of, geometry, owners=None):
    """Every triangle of the scene's meshes in the scene's space, as the engine builds a
    level's collision from them (crates/bevy_ps2/src/scene.rs, Parsed::triangles). With
    `owners` (a list), the object each triangle belongs to is added to it."""
    world, triangles = {}, []
    for index in order:
        node = nodes[index]
        own = trs_matrix(node)
        parent = parent_of.get(index)
        world[index] = multiply(world[parent], own) if parent is not None else own
        if "mesh" not in node:
            continue
        m = world[index]
        for positions, indices in geometry[node["mesh"]]:
            moved = [
                tuple(m[r][0] * p[0] + m[r][1] * p[1] + m[r][2] * p[2] + m[r][3] for r in range(3))
                for p in positions
            ]
            triangles += [(moved[indices[i]], moved[indices[i + 1]], moved[indices[i + 2]]) for i in range(0, len(indices) - 2, 3)]
            if owners is not None:
                owners += [index] * (len(indices) // 3)
    if len(triangles) > 65535:
        fail(
            f"the collision has {len(triangles)} triangles; a level holds 65535 at most. "
            "Cut the level into tiles (one COL_ collection each), or make the collision coarser."
        )
    return triangles


def grid_of(triangles, cell):
    """How the engine's lookup grid holds `triangles` with cells of `cell` metres (as
    Collision::from_triangles_with_cell builds it): (cells across, cells deep, the most
    triangles in one cell, the mean of the cells that hold any)."""
    xs = [c[0] for t in triangles for c in t]
    zs = [c[2] for t in triangles for c in t]
    low_x, low_z = min(xs), min(zs)
    # The grid holds 64 cells a side: for a wider level the cells grow to cover it.
    cell = max(cell, max(max(xs) - low_x, max(zs) - low_z) / 64.0)

    def at(v):
        return min(int(max(v, 0.0) / cell), 63)

    across, deep = at(max(xs) - low_x) + 1, at(max(zs) - low_z) + 1
    counts = [0] * (across * deep)
    for t in triangles:
        x0, x1 = at(min(c[0] for c in t) - low_x), min(at(max(c[0] for c in t) - low_x), across - 1)
        z0, z1 = at(min(c[2] for c in t) - low_z), min(at(max(c[2] for c in t) - low_z), deep - 1)
        for z in range(z0, z1 + 1):
            for x in range(x0, x1 + 1):
                counts[z * across + x] += 1
    filled = [n for n in counts if n]
    return across, deep, max(counts), sum(filled) / max(1, len(filled))


def collision_grid(triangles):
    """The lookup cell for a level's collision: about the size of its triangles (the
    research behind it: a cell much larger than the triangles makes every question try
    many of them; a much smaller one costs memory and gains little). The rule: the middle
    (median) of the triangles' sizes seen from above (the larger of how far each reaches
    along x and along z), rounded up to half a metre, kept between 1 and 8 m, and no
    smaller than the level's size over 64 (the grid holds 64 cells a side). The engine
    uses it only when the game asks (`Scenes::use_converter_cells`)."""
    if not triangles:
        return None
    sizes = sorted(max(max(c[0] for c in t) - min(c[0] for c in t), max(c[2] for c in t) - min(c[2] for c in t)) for t in triangles)
    median = sizes[len(sizes) // 2]
    xs = [c[0] for t in triangles for c in t]
    zs = [c[2] for t in triangles for c in t]
    widest = max(max(xs) - min(xs), max(zs) - min(zs))
    cell = math.ceil(max(median, widest / 64.0) * 2.0) / 2.0
    cell = min(8.0, max(1.0, cell))
    chosen, fixed = grid_of(triangles, cell), grid_of(triangles, 4.0)
    return {
        "cell": cell,
        # Wider than 64 cells of 8 m: the engine makes the cells this large to cover it.
        "grown": widest / 64.0 if widest > 64.0 * 8.0 else None,
        "widest": widest,
        "median": median,
        # (cells across, cells deep, most triangles in a cell, mean in a cell that has any)
        "chosen": chosen,
        "fixed": fixed,
    }


def describe_grid(grid, cell):
    across, deep, most, mean = grid
    return f"{across}x{deep} cells of {cell:g} m, at most {most} triangles in one, {mean:.1f} in each that has any"


# -- Grab points (ledges) ------------------------------------------------------------
#
# A ledge is an edge a character can take hold of: where a floor that can be stood on
# (its direction within about 37° of up) meets a wall below it (within about 20° of
# upright), with the ground at least `ledge-drop` below on the outside and nothing within
# a character's height above the floor. They are found in a COL_ file's triangles, cut
# into pieces that each lie in one square of a grid, and written per square, so that the
# game looks only at the squares near a point (crates/bevy_ps2/src/grab.rs reads them;
# docs/collision.md, "Grab points and vaulting", says how to use them).
#
# Custom properties of an object in the COL_ collection: `NoGrab` (its edges are never
# ledges, though it still blocks the room above others) and `Ledge` (the open edges of its
# floors count too: a plank or a beam without sides of its own).
LEDGE_RULES = {
    # the least upward part of a floor's direction (cos 37°)
    "ledge-top": 0.8,
    # the most upward part of a wall's direction (sin 20°)
    "ledge-wall": 0.35,
    # metres: a shorter piece is no ledge
    "ledge-length": 0.3,
    # metres from the edge down to the ground in front of the wall (less is a step)
    "ledge-drop": 0.5,
    # metres of room above the floor, a little way in from the edge
    "ledge-headroom": 1.8,
    # metres: side of a square of the ledges' grid (larger in a level over 64 squares wide)
    "ledge-cell": 4.0,
}
# How far in from the edge the room above is looked for, and how far apart along a
# ledge (both in metres).
LEDGE_INSET = 0.3
LEDGE_SAMPLE = 0.25
# A ledge whose objects all say `NoGrab`: never. `Ledge`: open edges count.
MARK_PLAIN, MARK_LEDGE, MARK_NONE = 0, 1, 2


def ledge_rules(options):
    """The rules, with any `--ledge-...=<number>` given to the converter in their place."""
    rules = dict(LEDGE_RULES)
    for key, value in (options or {}).items():
        if key in rules:
            rules[key] = float(value)
    return rules


def ledge_mark(node):
    """What an object of a COL_ collection says about its edges. The two properties are
    switches (see `lod.switch_on`): `NoGrab` = off is the same as no `NoGrab`."""
    extras = node.get("extras") if isinstance(node.get("extras"), dict) else {}
    if lod.switch_on(extras.get("NoGrab")):
        return MARK_NONE
    if lod.switch_on(extras.get("Ledge")):
        return MARK_LEDGE
    return MARK_PLAIN


class Columns:
    """The triangles by squares of the ground they cover, for the up-and-down looks
    (the room above a ledge, the drop below it)."""

    SIDE = 2.0

    def __init__(self, triangles):
        self.triangles, self.squares = triangles, {}
        for number, t in enumerate(triangles):
            for x in range(self.at(min(c[0] for c in t)), self.at(max(c[0] for c in t)) + 1):
                for z in range(self.at(min(c[2] for c in t)), self.at(max(c[2] for c in t)) + 1):
                    self.squares.setdefault((x, z), []).append(number)

    def at(self, v):
        return int(math.floor(v / self.SIDE))

    def heights(self, x, z):
        """The heights of the surfaces straight above or below (x, z)."""
        out = []
        for number in self.squares.get((self.at(x), self.at(z)), ()):
            (ax, ay, az), (bx, by, bz), (cx, cy, cz) = self.triangles[number]
            area = (bx - ax) * (cz - az) - (cx - ax) * (bz - az)
            if abs(area) < 1e-9:
                continue  # upright: seen from above, a line
            u = ((bx - x) * (cz - z) - (cx - x) * (bz - z)) / area
            v = ((cx - x) * (az - z) - (ax - x) * (cz - z)) / area
            w = 1.0 - u - v
            if min(u, v, w) >= -1e-6:
                out.append(u * ay + v * by + w * cy)
        return out


def unit_normal(t):
    (ax, ay, az), (bx, by, bz), (cx, cy, cz) = t
    ux, uy, uz, vx, vy, vz = bx - ax, by - ay, bz - az, cx - ax, cy - ay, cz - az
    n = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx)
    length = math.sqrt(sum(c * c for c in n))
    return tuple(c / length for c in n) if length > 1e-12 else None


def find_ledges(triangles, marks, rules):
    """The ledges among `triangles`: (start, end, outward direction (x, z)), each in one
    square of the ledges' grid, in the order they are written. Deterministic: the same
    triangles always give the same bytes."""
    if not triangles:
        return []
    # Corners are matched to the millimetre, so that the edges of separate triangles meet.
    def key(p):
        return (round(p[0] * 1000), round(p[1] * 1000), round(p[2] * 1000))

    edges = {}
    for number, t in enumerate(triangles):
        for j in range(3):
            ka, kb = key(t[j]), key(t[(j + 1) % 3])
            if ka != kb:
                edges.setdefault((min(ka, kb), max(ka, kb)), []).append((number, t[(j + 2) % 3]))
    normals = [unit_normal(t) for t in triangles]
    top, wall = rules["ledge-top"], rules["ledge-wall"]
    pieces = []
    for (ka, kb), users in sorted(edges.items()):
        a, b = tuple(v / 1000.0 for v in ka), tuple(v / 1000.0 for v in kb)
        across = math.hypot(b[0] - a[0], b[2] - a[2])
        if across < 1e-4 or abs(b[1] - a[1]) > 0.5 * across:
            continue  # upright, or too steep along itself to hang on
        low = min(a[1], b[1]) - 0.05
        for number, third in users:
            n = normals[number]
            if marks[number] == MARK_NONE or n is None or abs(n[1]) < top:
                continue
            walls = [
                other
                for other, corner in users
                if other != number and normals[other] is not None and abs(normals[other][1]) <= wall and corner[1] < low
            ]
            if not walls and not (len(users) == 1 and marks[number] == MARK_LEDGE):
                continue
            # Out: across the edge, away from the floor's third corner.
            out = ((b[2] - a[2]) / across, -(b[0] - a[0]) / across)
            if out[0] * (third[0] - a[0]) + out[1] * (third[2] - a[2]) > 0:
                out = (-out[0], -out[1])
            # Start and end in a fixed order: with the outside on the right.
            if (b[0] - a[0]) * -out[1] + (b[2] - a[2]) * out[0] < 0:
                pieces.append((b, a, out))
            else:
                pieces.append((a, b, out))
    ledges = join_ledges(sorted(set(pieces)))
    columns = Columns(triangles)
    kept = []
    for start, end, out in ledges:
        kept += room_along(start, end, out, columns, rules)
    return cut_into_squares(kept, rules["ledge-cell"])


def join_ledges(pieces):
    """Pieces that carry on from one another in a straight line, facing the same way,
    become one."""
    by_start = {}
    for piece in pieces:
        by_start.setdefault(piece[0], []).append(piece)
    used, out = set(), []
    for piece in pieces:
        if piece in used:
            continue
        used.add(piece)
        # Back to the first of the run: a piece that ends where this one starts.
        start, end, facing = piece
        while True:
            for other in by_start.get(end, ()):
                if other not in used and other[2] == facing and straight(start, end, other[1]):
                    used.add(other)
                    end = other[1]
                    break
            else:
                break
        out.append((start, end, facing))
    # Runs that begin inside another run's start (the first piece found was not the
    # first of its line): join those too.
    changed = True
    while changed:
        changed = False
        ends = {(e, f): i for i, (s, e, f) in enumerate(out)}
        for i, (start, end, facing) in enumerate(out):
            j = ends.get((start, facing))
            if j is not None and j != i and straight(out[j][0], start, end):
                out[j] = (out[j][0], end, facing)
                del out[i]
                changed = True
                break
    return out


def straight(a, b, c):
    """Whether b lies on the straight line from a to c (they carry on, not turn)."""
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - b[i] for i in range(3)]
    lu, lv = math.sqrt(sum(x * x for x in u)), math.sqrt(sum(x * x for x in v))
    return lu > 0 and lv > 0 and sum(x * y for x, y in zip(u, v)) / (lu * lv) > 0.999


def room_along(start, end, out, columns, rules):
    """The parts of a ledge with ground far enough below and room above: looked at every
    LEDGE_SAMPLE metres along it."""
    length = math.sqrt(sum((end[i] - start[i]) ** 2 for i in range(3)))
    steps = max(1, int(math.ceil(length / LEDGE_SAMPLE)))
    good = []
    for k in range(steps):
        t = (k + 0.5) / steps
        p = [start[i] + (end[i] - start[i]) * t for i in range(3)]
        # Below, just outside the wall: the highest surface under the edge.
        under = [h for h in columns.heights(p[0] + out[0] * 0.1, p[2] + out[1] * 0.1) if h < p[1] - 0.05]
        drop_ok = not under or p[1] - max(under) >= rules["ledge-drop"]
        # Above, a little way in: nothing from (about) the floor up to the headroom. The
        # floor itself may rise a little going in; it is not in the way.
        above = columns.heights(p[0] - out[0] * LEDGE_INSET, p[2] - out[1] * LEDGE_INSET)
        free = not any(p[1] + LEDGE_INSET + 0.05 < h <= p[1] + rules["ledge-headroom"] for h in above)
        good.append(drop_ok and free)
    out_pieces, k = [], 0
    while k < steps:
        if not good[k]:
            k += 1
            continue
        first = k
        while k < steps and good[k]:
            k += 1
        t0, t1 = first / steps, k / steps
        if (t1 - t0) * length >= rules["ledge-length"]:
            a = tuple(start[i] + (end[i] - start[i]) * t0 for i in range(3))
            b = tuple(start[i] + (end[i] - start[i]) * t1 for i in range(3))
            out_pieces.append((a, b, out))
    return out_pieces


def cut_into_squares(ledges, cell):
    """The ledges cut where they cross the lines of the grid, with the grid: (cell,
    origin x, origin z, across, deep, [(square, start, end, out)] sorted by square)."""
    if not ledges:
        return None
    xs = [p[0] for s, e, _ in ledges for p in (s, e)]
    zs = [p[2] for s, e, _ in ledges for p in (s, e)]
    low_x, low_z = min(xs), min(zs)
    cell = max(cell, max(max(xs) - low_x, max(zs) - low_z) / 63.5)
    across = min(int((max(xs) - low_x) / cell), 63) + 1
    deep = min(int((max(zs) - low_z) / cell), 63) + 1
    pieces = []
    for start, end, out in ledges:
        cuts = {0.0, 1.0}
        for axis, low in ((0, low_x), (2, low_z)):
            a, b = start[axis] - low, end[axis] - low
            if abs(b - a) > 1e-9:
                for line in range(int(math.floor(min(a, b) / cell)) + 1, int(math.floor(max(a, b) / cell)) + 1):
                    t = (line * cell - a) / (b - a)
                    if 0.0 < t < 1.0:
                        cuts.add(t)
        cuts = sorted(cuts)
        for t0, t1 in zip(cuts, cuts[1:]):
            if t1 - t0 < 1e-6:
                continue
            a = tuple(start[i] + (end[i] - start[i]) * t0 for i in range(3))
            b = tuple(start[i] + (end[i] - start[i]) * t1 for i in range(3))
            mx, mz = (a[0] + b[0]) / 2 - low_x, (a[2] + b[2]) / 2 - low_z
            square = min(int(mz / cell), deep - 1) * across + min(int(mx / cell), across - 1)
            pieces.append((square, a, b, out))
    pieces.sort()
    if len(pieces) > 65535:
        fail(f"{len(pieces)} ledge pieces; 65535 at most")
    return cell, low_x, low_z, across, deep, pieces


def ledge_block(ledges):
    """The grab points as written at the end of a COL_ file, after its cell figures:
    f32 square side, f32 origin x, z; u16 squares across, deep; u16 ledges; for each
    square and one more, u16 its first ledge; then each ledge: 3 f32 start, 3 f32 end,
    f32 outward x, z (along the ground, length 1). Then u32 the length of all that, and
    "LDGE": the engine finds them from the end of the file, and its scene loader, which
    stops after the cell, never reads them (crates/bevy_ps2/src/grab.rs)."""
    cell, low_x, low_z, across, deep, pieces = ledges
    body = struct.pack("<3f3H", cell, low_x, low_z, across, deep, len(pieces))
    first, at = [], 0
    for square in range(across * deep + 1):
        while at < len(pieces) and pieces[at][0] < square:
            at += 1
        first.append(at)
    body += struct.pack(f"<{len(first)}H", *first)
    for _, a, b, out in pieces:
        body += struct.pack("<8f", *a, *b, *out)
    return body + struct.pack("<I", len(body)) + b"LDGE"


def describe_ledges(ledges):
    if not ledges:
        return "none"
    cell, _, _, across, deep, pieces = ledges
    metres = sum(math.dist(a, b) for _, a, b, _ in pieces)
    size = len(ledge_block(ledges))
    return (
        f"{len(pieces)} pieces, {metres:.1f} m in all, in {across}x{deep} squares of {cell:g} m "
        f"({size} bytes)"
    )


def self_test():
    """Checks the cutting into pieces on a flat grid of 8 by 8 squares of 4 m."""
    positions = [(x * 4.0, 0.0, z * 4.0) for z in range(9) for x in range(9)]
    colours = [(x / 8.0, z / 8.0, 0.5, 1.0) for z in range(9) for x in range(9)]
    indices = []
    for z in range(8):
        for x in range(8):
            a, b, c, d = z * 9 + x, z * 9 + x + 1, (z + 1) * 9 + x, (z + 1) * 9 + x + 1
            indices += [a, c, b, b, c, d]
    part = {"name": "Grid", "columns": [positions, [], [], colours, []], "indices": indices, "material": 0}
    checks = []
    pieces = cut_part(part, 16.0)
    checks.append(("32 m cut at 16 m: four pieces of 32 triangles", [len(p["indices"]) // 3 for p in pieces] == [32] * 4))
    whole = sorted(tuple(sorted(positions[i] for i in indices[t : t + 3])) for t in range(0, len(indices), 3))
    cut = sorted(tuple(sorted(p["columns"][0][i] for i in p["indices"][t : t + 3])) for p in pieces for t in range(0, len(p["indices"]), 3))
    checks.append(("every triangle is in exactly one piece, unchanged", whole == cut))
    checks.append(("each piece keeps only its own corners (25)", all(len(p["columns"][0]) == 25 for p in pieces)))
    checks.append(("colours follow their corners", all(p["columns"][3][i] == colours[positions.index(p["columns"][0][i])] for p in pieces for i in range(25))))
    checks.append(("empty columns stay empty", all(p["columns"][1] == [] and p["columns"][4] == [] for p in pieces)))
    checks.append(("a cell larger than the mesh leaves it whole", cut_part(part, 64.0) == [part]))
    small = {"name": "Crate", "columns": [[(-1.0, 0.0, -1.0), (1.0, 0.0, -1.0), (1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)], [], [], [], []], "indices": [0, 1, 2, 0, 2, 3], "material": 0}
    checks.append(("a small mesh across a grid line stays whole", cut_part(small, 16.0) == [small]))
    checks.append(("8 m: sixteen pieces", len(cut_part(part, 8.0)) == 16))
    notes = []
    checks.append(("a setting that is not a number is refused", draw_cell("big", "x", notes) is None and len(notes) == 1 and draw_cell(32, "x", notes) == 32.0))
    marks = [ledge_mark({"extras": extras}) for extras in ({"NoGrab": "off"}, {"NoGrab": "false"}, {"NoGrab": 0}, {"Ledge": "no"}, {"Ledge": False}, {})]
    checks.append(("NoGrab and Ledge switched off are as if they were not there", marks == [MARK_PLAIN] * 6))
    marks = [ledge_mark({"extras": extras}) for extras in ({"NoGrab": 1}, {"NoGrab": "on"}, {"NoGrab": True, "Ledge": True}, {"Ledge": 1.0}, {"Ledge": "yes"}, {"NoGrab": "off", "Ledge": "on"})]
    checks.append(("switched on they mark the object", marks == [MARK_NONE, MARK_NONE, MARK_NONE, MARK_LEDGE, MARK_LEDGE, MARK_LEDGE]))
    # A figure placed as a collection instance, its copy dropped: marker, level's own
    # figure (skin 1), the copy's bone and body (skin 0).
    figure = {"scenes": [{"nodes": [0, 1, 2]}], "nodes": [{"name": "Player"}, {"name": "Bone"}, {"name": "Body", "skin": 1}, {"name": "Copy.Bone", "extras": {"Event.Walk.Step": 0.1}}, {"name": "Copy.Body", "skin": 0}], "skins": [{"joints": [3]}, {"joints": [1]}]}
    drop_armatures(figure, in_scene(figure))
    checks.append(("a dropped copy's armature and events go with it", figure["skins"] == [{"joints": [1]}] and figure["nodes"][3] == {"name": "Copy.Bone"}))
    checks.append(("the armatures that stay are counted anew", figure["nodes"][2]["skin"] == 0 and "skin" not in figure["nodes"][4]))
    failed = [name for name, passed in checks if not passed]
    for name, passed in checks:
        print(f"  {'ok  ' if passed else 'FAIL'} {name}")
    print(f"gltf2scene: self-test: {len(checks) - len(failed)} of {len(checks)} passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = dict(a[2:].split("=", 1) for a in sys.argv[1:] if a.startswith("--") and "=" in a)
    if len(args) not in (1, 2, 3):
        sys.exit(__doc__)
    folder = args[1] if len(args) >= 2 else os.path.dirname(os.path.abspath(args[0]))
    os.makedirs(folder, exist_ok=True)
    convert(args[0], folder, int(options.get("max-size", 256)), args[2] if len(args) == 3 else "", options)
