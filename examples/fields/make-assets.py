#!/usr/bin/env python3
"""Makes this example's world: four tiles of rolling fields in a row and three props.

    assets/levels/LVL_Field_10x20.glb ... LVL_Field_13x20.glb   what is drawn
    assets/collision/COL_Field_10x20.glb ... COL_Field_13x20.glb what is walked on
    assets/props/PROP_Post.glb                                   a post
    assets/props/PROP_Beacon.glb, _LOD1, _LOD2                   a beacon in three versions

The tiles are 128 m a side, each exported around its own middle, and named from
(10, 20): the game's tile (0, 0) is `Field_10x20` (`Tiles::origin(10, 20)`), and tile
(-1, 0) has no file at all (it is the sea). The ground's height is one function of the
world's x and z, so two tiles have the same heights where they meet.

Each tile's collision also has a skirt: a wall going 3 m down all round its edge, the
way tiles are often made so that no crack shows. Where a tile meets the next, the
converter sees a floor's edge above a wall going down: a ledge. Streaming leaves
those out (`Tiles::seam_margin`); a real ledge, the top of a block in tile (1, 0),
stays.

What each tile holds (its top-level objects, which the game spawns by distance):
the ground; a few rocks (boxes); in tile (0, 0) a post (`PropSpawn = "Post"`) near the
start; in tile (2, 0) a beacon (`PropSpawn = "Beacon"`, `PropLodDistances = "30,70"`):
`PROP_Beacon` up to 30 m away, `PROP_Beacon_LOD1` up to 70 m, `PROP_Beacon_LOD2`
beyond.

Everything is generated here, so the repository needs no modelling program to make it
again: `python3 examples/fields/make-assets.py`.
"""
import json, math, os, struct, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
TILE = 128.0
STEP = 8.0  # the ground's squares
ORIGIN = (10, 20)  # the name of the tile whose middle is the world's origin
TILES = [(0, 0), (1, 0), (2, 0), (3, 0)]
SKIRT = 3.0
# World places (x, z) of the post and the beacon, as the game's checks know them.
POST = (-20.0, 6.0)
BEACON = (315.0, 10.0)
# The block with a real ledge on top, in tile (1, 0): low corner and high corner (x, z),
# and its height above the ground at its middle.
BLOCK = ((140.0, -26.0), (150.0, -16.0), 2.0)


def height(x, z):
    """The ground's height at a world place: gentle hills, the same in every tile."""
    return 1.5 * math.sin(x / 23.0) + 1.2 * math.cos(z / 17.0) + 0.8 * math.sin((x + z) / 41.0)


def png(width, height_, pixels):
    """A PNG file of RGBA pixels (rows of (r, g, b, a))."""
    raw = b"".join(b"\0" + bytes(c for p in row for c in p) for row in pixels)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height_, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw))
        + chunk(b"IEND", b"")
    )


def checker(size, a, b):
    return png(size, size, [[a if (x // 4 + y // 4) % 2 else b for x in range(size)] for y in range(size)])


class Glb:
    """A small glTF writer: meshes, materials (with an optional picture) and nodes."""

    def __init__(self):
        self.blob, self.views, self.accessors = bytearray(), [], []
        self.meshes, self.materials, self.nodes, self.images, self.textures = [], [], [], [], []

    def push(self, data, count, kind, component, target=None, extra=None):
        while len(self.blob) % 4:
            self.blob.append(0)
        view = {"buffer": 0, "byteOffset": len(self.blob), "byteLength": len(data)}
        if target:
            view["target"] = target
        self.views.append(view)
        self.blob.extend(data)
        accessor = {"bufferView": len(self.views) - 1, "componentType": component, "count": count, "type": kind}
        accessor.update(extra or {})
        self.accessors.append(accessor)
        return len(self.accessors) - 1

    def material(self, name, color, picture=None, called=None):
        """`called`: the picture's name. One that starts with `SHARED_` is one for all tiles."""
        pbr = {"baseColorFactor": list(color) + [1.0], "metallicFactor": 0.0}
        if picture is not None:
            self.push(picture, 0, "SCALAR", 5121)
            self.accessors.pop()
            self.images.append({"bufferView": len(self.views) - 1, "mimeType": "image/png"})
            if called is not None:
                self.images[-1]["name"] = called
            self.textures.append({"source": len(self.images) - 1})
            pbr["baseColorTexture"] = {"index": len(self.textures) - 1}
        self.materials.append({"name": name, "pbrMetallicRoughness": pbr})
        return len(self.materials) - 1

    def mesh(self, name, positions, triangles, material, uvs=None):
        flat = [c for p in positions for c in p]
        lo = [min(p[i] for p in positions) for i in range(3)]
        hi = [max(p[i] for p in positions) for i in range(3)]
        attributes = {
            "POSITION": self.push(struct.pack(f"<{len(flat)}f", *flat), len(positions), "VEC3", 5126, 34962, {"min": lo, "max": hi})
        }
        if uvs:
            flat_uv = [c for t in uvs for c in t]
            attributes["TEXCOORD_0"] = self.push(struct.pack(f"<{len(flat_uv)}f", *flat_uv), len(uvs), "VEC2", 5126, 34962)
        indices = [i for t in triangles for i in t]
        index = self.push(struct.pack(f"<{len(indices)}H", *indices), len(indices), "SCALAR", 5123, 34963)
        self.meshes.append({"name": name, "primitives": [{"attributes": attributes, "indices": index, "material": material}]})
        return len(self.meshes) - 1

    def node(self, name, mesh=None, at=(0, 0, 0), extras=None):
        node = {"name": name, "translation": list(at)}
        if mesh is not None:
            node["mesh"] = mesh
        if extras:
            node["extras"] = extras
        self.nodes.append(node)

    def write(self, path):
        doc = {
            "asset": {"version": "2.0", "generator": "examples/fields/make-assets.py"},
            "scene": 0,
            "scenes": [{"name": "Scene", "nodes": list(range(len(self.nodes)))}],
            "nodes": self.nodes,
            "meshes": self.meshes,
            "materials": self.materials,
            "buffers": [{"byteLength": len(self.blob)}],
            "bufferViews": self.views,
            "accessors": self.accessors,
        }
        if self.images:
            doc["images"], doc["textures"] = self.images, self.textures
        text = json.dumps(doc, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        while len(self.blob) % 4:
            self.blob.append(0)
        glb = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(self.blob))
        glb += struct.pack("<I4s", len(text), b"JSON") + text
        glb += struct.pack("<I4s", len(self.blob), b"BIN\0") + bytes(self.blob)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(glb)
        print(f"{os.path.relpath(path, HERE)}: {len(self.nodes)} objects, {len(glb)} bytes")


def ground(tile):
    """The ground of a tile, in its own space: corners, triangles (anticlockwise from
    above) and texture coordinates."""
    ox, oz = tile[0] * TILE, tile[1] * TILE
    n = int(TILE / STEP)
    positions, uvs, triangles = [], [], []
    for j in range(n + 1):
        for i in range(n + 1):
            x, z = -TILE / 2 + i * STEP, -TILE / 2 + j * STEP
            positions.append((x, height(x + ox, z + oz), z))
            uvs.append((i * 0.5, j * 0.5))
    for j in range(n):
        for i in range(n):
            a = j * (n + 1) + i
            b, c, d = a + 1, a + n + 1, a + n + 2
            triangles += [(a, c, b), (b, c, d)]
    return positions, triangles, uvs


def skirt(tile):
    """A wall 3 m down all round the tile's edge, facing out."""
    ox, oz = tile[0] * TILE, tile[1] * TILE
    n = int(TILE / STEP)
    h = TILE / 2
    positions, triangles = [], []
    edges = [
        [(-h + i * STEP, -h) for i in range(n + 1)],  # north edge, facing −z
        [(h, -h + i * STEP) for i in range(n + 1)],  # east, +x
        [(h - i * STEP, h) for i in range(n + 1)],  # south, +z
        [(-h, h - i * STEP) for i in range(n + 1)],  # west, −x
    ]
    for edge in edges:
        for (x0, z0), (x1, z1) in zip(edge, edge[1:]):
            base = len(positions)
            y0, y1 = height(x0 + ox, z0 + oz), height(x1 + ox, z1 + oz)
            positions += [(x0, y0, z0), (x1, y1, z1), (x1, y1 - SKIRT, z1), (x0, y0 - SKIRT, z0)]
            triangles += [(base, base + 1, base + 2), (base, base + 2, base + 3)]
    return positions, triangles


def box(low, high):
    """The twelve triangles of a box, anticlockwise seen from outside."""
    corner = lambda i: (high[0] if i & 1 else low[0], high[1] if i & 2 else low[1], high[2] if i & 4 else low[2])
    faces = [[1, 3, 7, 5], [0, 4, 6, 2], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1]]
    positions = [corner(i) for i in range(8)]
    triangles = [t for f in faces for t in ((f[0], f[1], f[2]), (f[0], f[2], f[3]))]
    return positions, triangles


def ball(radius, around, up):
    """A ball of `around` x `up` squares, its bottom at 0."""
    positions, triangles = [], []
    for j in range(up + 1):
        a = math.pi * j / up
        for i in range(around):
            b = 2 * math.pi * i / around
            positions.append((radius * math.sin(a) * math.cos(b), radius * (1 - math.cos(a)), radius * math.sin(a) * math.sin(b)))
    for j in range(up):
        for i in range(around):
            p, q = j * around + i, j * around + (i + 1) % around
            triangles += [(p, q, p + around), (q, q + around, p + around)]
    return positions, triangles


def tile_files(tile):
    ox, oz = tile[0] * TILE, tile[1] * TILE
    name = f"Field_{tile[0] + ORIGIN[0]:02}x{tile[1] + ORIGIN[1]:02}"
    shade = 0.35 + 0.15 * tile[0]
    # What is drawn.
    glb = Glb()
    # The same picture in every tile (`SHARED_`: in video memory once), in a shade of its own.
    grass = glb.material("Grass", (1.0, 0.55 + 0.15 * tile[0], 1.0), checker(32, (70, 195, 60, 255), (95, 170, 70, 255)), "SHARED_grass")
    stone = glb.material("Stone", (shade + 0.2, shade + 0.2, shade + 0.25))
    positions, triangles, uvs = ground(tile)
    glb.node("Ground", glb.mesh("Ground", positions, triangles, grass, uvs))
    for k in range(3):
        x, z = -40.0 + 35.0 * k, -12.0 - 9.0 * k
        y = height(x + ox, z + oz)
        positions, triangles = box((-1.0, 0.0, -1.0), (1.0, 1.5 + 0.5 * k, 1.0))
        glb.node(f"Rock.{k:03}", glb.mesh(f"Rock.{k:03}", positions, triangles, stone), (x, y, z))
    if tile == (1, 0):
        (x0, z0), (x1, z1), rise = BLOCK
        mx, mz = (x0 + x1) / 2 - ox, (z0 + z1) / 2 - oz
        y = height(mx + ox, mz + oz)
        positions, triangles = box((x0 - ox, y - 1.0, z0 - oz), (x1 - ox, y + rise, z1 - oz))
        glb.node("Block", glb.mesh("Block", positions, triangles, stone))
    for (place, prop, extras) in ((POST, "Post", {}), (BEACON, "Beacon", {"PropLodDistances": "30,70"})):
        x, z = place[0] - ox, place[1] - oz
        if abs(x) <= TILE / 2 and abs(z) <= TILE / 2:
            glb.node(prop, None, (x, height(place[0], place[1]), z), dict(extras, PropSpawn=prop))
    glb.write(os.path.join(HERE, "assets", "levels", f"LVL_{name}.glb"))
    # What is walked on: the ground, its skirt and the block.
    glb = Glb()
    dirt = glb.material("Dirt", (0.5, 0.4, 0.3))
    positions, triangles, _ = ground(tile)
    glb.node("Ground", glb.mesh("Ground", positions, triangles, dirt))
    positions, triangles = skirt(tile)
    glb.node("Skirt", glb.mesh("Skirt", positions, triangles, dirt))
    if tile == (1, 0):
        (x0, z0), (x1, z1), rise = BLOCK
        mx, mz = (x0 + x1) / 2, (z0 + z1) / 2
        y = height(mx, mz)
        positions, triangles = box((x0 - ox, y - 1.0, z0 - oz), (x1 - ox, y + rise, z1 - oz))
        glb.node("Block", glb.mesh("Block", positions, triangles, dirt))
    glb.write(os.path.join(HERE, "assets", "collision", f"COL_{name}.glb"))


def props():
    glb = Glb()
    wood = glb.material("Wood", (0.55, 0.35, 0.2))
    positions, triangles = box((-0.15, 0.0, -0.15), (0.15, 2.0, 0.15))
    glb.node("Post", glb.mesh("Post", positions, triangles, wood))
    glb.write(os.path.join(HERE, "assets", "props", "PROP_Post.glb"))
    # The beacon: a ball on a box, finer and coarser.
    for suffix, around, up in (("", 16, 12), ("_LOD1", 8, 6), ("_LOD2", 0, 0)):
        glb = Glb()
        light = glb.material("Light", (1.0, 1.0, 1.0), checker(16, (250, 200, 60, 255), (240, 120, 40, 255)))
        if around:
            positions, triangles = ball(1.2, around, up)
            positions = [(x, y + 2.0, z) for x, y, z in positions]
            uvs = [(i % around / around, (i // around) / up) for i in range(len(positions))]
            glb.node("Lamp", glb.mesh("Lamp", positions, triangles, light, uvs))
        positions, triangles = box((-0.4, 0.0, -0.4), (0.4, 2.0 if around else 4.4, 0.4))
        glb.node("Stand", glb.mesh("Stand", positions, triangles, light, [(0.0, 0.0)] * len(positions)))
        glb.write(os.path.join(HERE, "assets", "props", f"PROP_Beacon{suffix}.glb"))


for tile in TILES:
    tile_files(tile)
props()
