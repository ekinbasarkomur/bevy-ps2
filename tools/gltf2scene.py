#!/usr/bin/env python3
"""Converts a glTF scene (what Blender exports) into the compact scene file a PS2 game loads.

    tools/gltf2scene.py LVL_Island.glb [out-folder [name-prefix]]

In Blender: export the collection as glTF 2.0, format "glTF Binary (.glb)", with "+Y Up"
left on and "Custom Properties" switched on (Include > Data).

Writes `<name>.scn` and one `<name>.<n>.qoi` picture per texture into the output folder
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
  - custom properties of objects (numbers, on/off, text): the game reads them to give
    objects behaviour. The engine itself knows a few (docs/BLENDER.md): among them
    `ScrollU` and `ScrollV` (numbers: a texture that moves) and `NoFog`
  - armatures: bones and each corner's two strongest bone weights
Not carried over: shape keys, roughness/metal/normal maps, anything
else a PS2 could not draw anyway. The tool says what it left out.

The file format is described in crates/bevy_ps2/src/scene.rs, which reads it.
"""
import io, json, math, os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qoi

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


def properties_of(node, notes):
    """An object's custom properties as (name, value) pairs: values are numbers or text."""
    out = []
    extras = node.get("extras")
    if not isinstance(extras, dict):
        return out
    for key, value in extras.items():
        # `Event.<animation>.<name>` is an animation event, not a property of the object.
        if key.startswith("Event.") and key.count(".") >= 2:
            continue
        # A property written as a small table with one entry ({"speed": 2}) counts as
        # that entry's value: `Rotate` = {"speed": 2} is the same as `Rotate` = 2.
        if isinstance(value, dict) and len(value) == 1:
            value = next(iter(value.values()))
        if isinstance(value, bool):
            value = 1.0 if value else 0.0
        if isinstance(value, (int, float)):
            out.append(text(key) + struct.pack("<Bf", 0, float(value)))
        elif isinstance(value, str):
            out.append(text(key) + struct.pack("<B", 1) + text(value))
        else:
            notes.append(f"object '{node.get('name')}': property '{key}' is neither a number nor text, left out")
    return out[:255]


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


def convert_texture(gltf, image_index, max_size, out_folder, name):
    """Writes one picture as QOI: sides rounded to powers of two, at most 256 colours."""
    try:
        from PIL import Image
    except ImportError:
        fail("Pillow is not installed (pip install -r requirements.txt); it is needed to convert textures")
    image = gltf.doc["images"][image_index]
    if "bufferView" in image:
        raw = gltf.view(image["bufferView"])[0]
    else:
        raw = gltf.external(image["uri"])
    picture = Image.open(io.BytesIO(raw)).convert("RGBA")

    def side(n):
        power = 1 << max(2, round(math.log2(max(n, 1))))
        return min(power, max_size)

    size = (side(picture.width), side(picture.height))
    if size != picture.size:
        picture = picture.resize(size, Image.LANCZOS)
    if len(set(picture.getdata())) > 256:
        picture = picture.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGBA")
    data = qoi.encode(picture.width, picture.height, list(picture.getdata()))
    open(os.path.join(out_folder, name), "wb").write(data)
    return picture.size


def text(s):
    raw = s.encode("utf-8")[:255]
    return struct.pack("<B", len(raw)) + raw


def convert(path, out_folder, max_size=256, prefix=""):
    gltf = Gltf(path)
    doc = gltf.doc
    stem = os.path.splitext(os.path.basename(path))[0]
    notes = []

    # Textures: only the ones a material uses as its base colour.
    texture_files, texture_of_image, texture_wrap = [], {}, []
    materials_out = []
    for material in doc.get("materials", []):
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
                    size = convert_texture(gltf, source, max_size, out_folder, name)
                    texture_of_image[key] = len(texture_files)
                    texture_files.append((prefix + name, size))
                    texture_wrap.append(repeat)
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
    # Primitives without a material get plain white.
    default_material = None

    # Meshes: each glTF primitive becomes one mesh; a glTF mesh is a run of them.
    meshes_out, mesh_runs = [], []
    # Each glTF mesh's corners and triangles, for the collision grid of a COL_ file.
    geometry = []
    triangles_total = 0
    for mesh in doc.get("meshes", []):
        first = len(meshes_out)
        geometry.append([])
        for primitive in mesh["primitives"]:
            if primitive.get("mode", 4) != 4:
                notes.append(f"mesh '{mesh.get('name')}': a part that is not triangles was left out")
                continue
            attributes = primitive["attributes"]
            positions = gltf.accessor(attributes["POSITION"])
            if len(positions) > 65535:
                fail(f"mesh '{mesh.get('name')}' has {len(positions)} corners; 65535 at most. Split it in Blender.")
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
                material = default_material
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

    # Nodes, in an order where every parent comes before its children.
    nodes = doc.get("nodes", [])
    parent_of = {}
    for index, node in enumerate(nodes):
        for child in node.get("children", []):
            parent_of[child] = index
    scene = doc.get("scenes", [{}])[doc.get("scene", 0)] if doc.get("scenes") else {}
    order, new_index = [], {}

    def visit(index):
        new_index[index] = len(order)
        order.append(index)
        for child in nodes[index].get("children", []):
            visit(child)

    for root in scene.get("nodes", [i for i in range(len(nodes)) if i not in parent_of]):
        visit(root)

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
        properties = properties_of(node, notes)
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
    grid = None
    if stem.startswith("COL_"):
        grid = collision_grid(world_triangles(nodes, order, parent_of, geometry))
    if events_out or grid:
        out += struct.pack("<H", len(events_out)) + b"".join(events_out)
    # A COL_ file ends with the lookup cell its triangles want (see collision_grid).
    if grid:
        out += b"CELL" + struct.pack("<2f3Hf3Hf", grid["cell"], grid["median"], *grid["chosen"], *grid["fixed"])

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
        print(
            f"gltf2scene:   collision: lookup cell {grid['cell']:g} m (triangles {grid['median']:.2f} m across, "
            f"the middle size); {describe_grid(grid['chosen'], grid['cell'])}; at the usual 4 m, "
            f"{describe_grid(grid['fixed'], 4.0)}"
        )
    for note in sorted(set(notes)):
        print(f"gltf2scene:   note: {note}")
    return target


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


def world_triangles(nodes, order, parent_of, geometry):
    """Every triangle of the scene's meshes in the scene's space, as the engine builds a
    level's collision from them (crates/bevy_ps2/src/scene.rs, Parsed::triangles)."""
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
    return triangles[:65535]


def grid_of(triangles, cell):
    """How the engine's lookup grid holds `triangles` with cells of `cell` metres (as
    Collision::from_triangles_with_cell builds it): (cells across, cells deep, the most
    triangles in one cell, the mean of the cells that hold any)."""
    xs = [c[0] for t in triangles for c in t]
    zs = [c[2] for t in triangles for c in t]
    low_x, low_z = min(xs), min(zs)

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
        "median": median,
        # (cells across, cells deep, most triangles in a cell, mean in a cell that has any)
        "chosen": chosen,
        "fixed": fixed,
    }


def describe_grid(grid, cell):
    across, deep, most, mean = grid
    return f"{across}x{deep} cells of {cell:g} m, at most {most} triangles in one, {mean:.1f} in each that has any"


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = dict(a[2:].split("=", 1) for a in sys.argv[1:] if a.startswith("--") and "=" in a)
    if len(args) not in (1, 2, 3):
        sys.exit(__doc__)
    folder = args[1] if len(args) >= 2 else os.path.dirname(os.path.abspath(args[0]))
    os.makedirs(folder, exist_ok=True)
    convert(args[0], folder, int(options.get("max-size", 256)), args[2] if len(args) == 3 else "")
