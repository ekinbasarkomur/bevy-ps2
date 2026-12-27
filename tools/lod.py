#!/usr/bin/env python3
"""Automatic levels of detail for tools/gltf2scene.py: fewer triangles and smaller
textures, made from a high-detail model, so that nobody has to make the console's
versions of a model by hand.

    tools/lod.py --self-test

What it does, for one object of a scene being converted (docs/lod.md says how to use it):

  - **The top version.** A model over its triangle budget (`LodTopTriangles`) is
    simplified to it, and its texture made no larger than `LodTopTexture`.
  - **The coarser versions.** `LodLevels` more versions, each with its own triangle
    target (`LodTriangles`: a share of the top version, or a count), texture side
    (`LodTextures`), number of colours (`LodColours`) and distance (`LodDistances`).
    They are written exactly as versions made by hand: objects named `<name>_LOD1`,
    `<name>_LOD2`, ... beside the object, with a `LodDistance` property.

The settings come from three places; a later one wins:

  1. the engine's defaults (DEFAULTS and KIND_DEFAULTS below);
  2. the game's `assets/lod.toml`: a `[default]` table for every model, a table per
     folder (`[props]`, `[characters]`, `[levels]`) and a table per file
     (`["PROP_Statue"]`);
  3. custom properties of the object in Blender (the same names).

The simplifier is the quadric error metric of Garland and Heckbert ("Surface
simplification using quadric error metrics", 1997), collapsing an edge onto one of its
two ends ("half-edge collapse", as meshoptimizer does): no new corners are made, so the
texture coordinates, colours and bone weights of what is kept are the model's own, and
no corner ever has more bones than the skin format allows. Edges where texture
coordinates or normals are split (seams), open edges and the edges between materials
are kept in place or moved only along themselves. Pure Python, deterministic (the same
model and settings give the same bytes) and cached (a hash of both).
"""
import hashlib, heapq, math, os, struct, sys

# Bumped whenever the simplifier's output could change: old cache entries are then unused.
SIMPLIFIER_VERSION = 1

# -- Switches --------------------------------------------------------------------------
#
# A custom property that is a switch (`NoGrab`, `Ledge`, `NoAutoLod` here; `Trigger`,
# `ColliderMarker`, `NoFog`, `SpawnPoint` in the game) is read the same way everywhere.
# The game's side of the rule is `Value::is_on` in crates/bevy_ps2/src/scene.rs.
OFF_WORDS = ("", "0", "off", "no", "false")


def switch_on(value):
    """Whether a switch with this value is on. Off: the number 0, an unticked box, and
    the texts "off", "no", "false", "0" and "" (capitals and spaces around them do not
    matter). On: everything else. A property that is not there at all is off too."""
    if isinstance(value, dict) and len(value) == 1:
        value = next(iter(value.values()))
    if value is None:
        return False
    if isinstance(value, str):
        return value.strip().lower() not in OFF_WORDS
    if isinstance(value, (bool, int, float)):
        return value != 0
    return True


# -- Settings --------------------------------------------------------------------------
#
# Triangles: a number up to 1.0 is a share (of the source for the top version, of the top
# version for the others); above 1 it is a count. 0 for the top means "no limit".
DEFAULTS = {
    # More versions after the top one. 0: none (automatic versions are asked for).
    "LodLevels": 0,
    # The top version's triangle budget per object, and its texture's longest side (0:
    # the converter's largest, 256 unless it was given --max-size).
    "LodTopTriangles": 2000,
    "LodTopTexture": 0,
    # One entry per coarser version; a list shorter than LodLevels goes on by the rule
    # in `expand` (a quarter of the triangles, half the texture side, twice the
    # distance, the same colours).
    "LodTriangles": [0.25],
    # 0: the top version's own texture and material, unchanged.
    "LodTextures": [],
    "LodColours": [255],
    "LodDistances": [15.0],
    # On: nothing automatic for this object (neither the top version nor the others).
    "NoAutoLod": False,
}
# What differs by the folder a model is in (assets/<folder>/): a boned character is bent
# on the main CPU, so its budget is smaller; a level's objects are large and seen up close.
KIND_DEFAULTS = {
    "characters": {"LodTopTriangles": 1000},
    "levels": {"LodTopTriangles": 4000},
}
KEYS = tuple(DEFAULTS)
# Settings of the converter that live in the same file and the same custom properties
# but are not about levels of detail (tools/gltf2scene.py reads them itself).
OTHER_KEYS = ("DrawCell",)
LISTS = ("LodTriangles", "LodTextures", "LodColours", "LodDistances")
# The prefix of a file's name, for a file outside the usual folders.
PREFIX_KIND = {"LVL_": "levels", "PROP_": "props", "CH_": "characters", "COL_": "collision"}
# The fewest triangles a version is cut to, and the smallest texture side.
FEWEST = 4
SMALLEST_TEXTURE = 8


def read_toml(path):
    """A settings file as {table: {key: value}}: tomllib where there is one (Python 3.11
    on), else a reader for the small part of TOML a settings file needs."""
    raw = open(path, "rb").read()
    try:
        import tomllib

        return tomllib.loads(raw.decode("utf-8"))
    except ImportError:
        pass
    import ast

    tables, table = {}, None
    for number, line in enumerate(raw.decode("utf-8").splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            table = tables.setdefault(line[1:-1].strip().strip('"'), {})
            continue
        if "=" not in line:
            raise ValueError(f"{path}:{number}: not `key = value`")
        key, value = (part.strip() for part in line.split("=", 1))
        value = {"true": "True", "false": "False"}.get(value, value)
        (tables if table is None else table)[key.strip('"')] = ast.literal_eval(value)
    return tables


def kind_of(stem, folder):
    """Which kind of model a file is: its folder inside assets/ ("props/"), or else the
    prefix of its name."""
    first = folder.strip("/").split("/")[0] if folder.strip("/") else ""
    if first:
        return first
    for prefix, kind in PREFIX_KIND.items():
        if stem.startswith(prefix):
            return kind
    return ""


def clean(table, where, notes):
    """The settings in `table` that are known, with their values checked."""
    out = {}
    for key, value in (table or {}).items():
        if key in OTHER_KEYS:
            continue
        if key not in KEYS:
            notes.append(f"{where}: '{key}' is not a level-of-detail setting, left out")
            continue
        if key in LISTS:
            value = value if isinstance(value, (list, tuple)) else [value]
            if any(isinstance(v, bool) or not isinstance(v, (int, float)) or v < 0 for v in value):
                notes.append(f"{where}: '{key}' must be a number or a list of numbers, left out")
                continue
            value = [float(v) for v in value]
        elif key == "NoAutoLod":
            value = switch_on(value)
        elif isinstance(value, bool) or not isinstance(value, (int, float)) or value < 0:
            notes.append(f"{where}: '{key}' must be a number, left out")
            continue
        out[key] = value
    return out


class Settings:
    """The settings of one file: the engine's, then the game's file, then (per object)
    the object's custom properties."""

    def __init__(self, stem, folder, path=None, notes=None):
        notes = notes if notes is not None else []
        self.kind = kind_of(stem, folder)
        self.base = dict(DEFAULTS)
        self.base.update(KIND_DEFAULTS.get(self.kind, {}))
        self.source = path if path and os.path.isfile(path) else None
        if self.source:
            tables = read_toml(self.source)
            name = os.path.basename(self.source)
            for table in ("default", self.kind, stem):
                if table and isinstance(tables.get(table), dict):
                    self.base.update(clean(tables[table], f"{name} [{table}]", notes))

    def of(self, extras, name, notes):
        """The settings of an object, given its custom properties."""
        out = dict(self.base)
        if isinstance(extras, dict):
            out.update(clean({k: v for k, v in extras.items() if k in KEYS}, f"object '{name}'", notes))
        return out


def expand(settings, top_texture):
    """The settings of each coarser version, as [(triangles, texture side, colours,
    distance)], LodLevels long. `top_texture` is the top version's longest side."""
    levels = int(settings["LodLevels"])
    lists = {key: list(settings[key]) for key in LISTS}
    out = []
    for k in range(levels):
        triangles = lists["LodTriangles"]
        if len(triangles) <= k:
            last = triangles[-1] if triangles else 1.0
            triangles.append(last * 0.25 if last <= 1.0 else max(FEWEST, last // 4))
        textures = lists["LodTextures"]
        if len(textures) <= k:
            last = textures[-1] if textures else top_texture
            # (0 is "the top version's texture", and stays so.)
            textures.append(max(SMALLEST_TEXTURE, last // 2) if last else 0)
        colours = lists["LodColours"]
        if len(colours) <= k:
            colours.append(colours[-1] if colours else 255)
        distances = lists["LodDistances"]
        if len(distances) <= k:
            distances.append(distances[-1] * 2.0 if distances else 15.0)
        out.append((triangles[k], int(textures[k]), int(min(255, max(2, colours[k]))), float(distances[k])))
    return out


def target(value, of):
    """A triangle target: a share of `of` (up to 1.0) or a count; never more than `of`."""
    if value <= 0:
        return of
    count = int(round(value * of)) if value <= 1.0 else int(value)
    return max(min(FEWEST, of), min(count, of))


# -- The simplifier --------------------------------------------------------------------
MANIFOLD, BORDER, SEAM, LOCKED = 0, 1, 2, 3
# How much an open edge resists being moved away from: its plane's error counts this many
# times a surface's.
BORDER_WEIGHT = 10.0
# A triangle may turn by at most this much (the cosine of the angle) in one collapse.
FLIP_COSINE = 0.25
# When no collapse is left before a target is reached (the strict rules can leave a
# coarse mesh of long slivers that cannot go further), the rules are relaxed step by
# step: (how far a triangle may turn, whether open edges and seams may move off their
# line). A corner whose texture coordinates would be lost is never collapsed.
STAGES = ((FLIP_COSINE, False), (0.0, False), (0.0, True))


def _plane_quadric(n, d, weight):
    a, b, c = n
    w = weight
    return [w * a * a, w * a * b, w * a * c, w * a * d, w * b * b, w * b * c, w * b * d, w * c * c, w * c * d, w * d * d]


def _add(q, r):
    for i in range(10):
        q[i] += r[i]


def _error(q, p):
    x, y, z = p
    return (
        q[0] * x * x + 2 * q[1] * x * y + 2 * q[2] * x * z + 2 * q[3] * x
        + q[4] * y * y + 2 * q[5] * y * z + 2 * q[6] * y
        + q[7] * z * z + 2 * q[8] * z + q[9]
    )


def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _cross(u, v):
    return (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])


def _dot(u, v):
    return u[0] * v[0] + u[1] * v[1] + u[2] * v[2]


def simplify(positions, indices, targets, bones=None):
    """Simplifies a mesh to each of `targets` (triangle counts, largest first).

    `positions` are the corners as the file has them (a corner where texture coordinates
    or normals differ is a separate corner at the same place); `indices` three corners a
    triangle; `bones`, if the mesh is boned, each corner's (bone, bone, share of the
    first out of 255). Returns, for each target, the triangles kept as a flat list of the
    original corners' numbers: as close to the target as the mesh allows without breaking
    a seam, an open edge or turning a triangle over."""
    # Corners at the same place are one point of the surface.
    point_of_corner, places, point = [], [], {}
    for p in positions:
        key = (p[0], p[1], p[2])
        if key not in point:
            point[key] = len(places)
            places.append(key)
        point_of_corner.append(point[key])
    tris = []
    for i in range(0, len(indices) - 2, 3):
        a, b, c = indices[i], indices[i + 1], indices[i + 2]
        if point_of_corner[a] != point_of_corner[b] != point_of_corner[c] != point_of_corner[a]:
            tris.append([a, b, c])
    points = len(places)
    tris_of = [set() for _ in range(points)]
    for t, tri in enumerate(tris):
        for w in tri:
            tris_of[point_of_corner[w]].add(t)

    # Edges, and what kind of point each end is.
    edges = {}
    for t, tri in enumerate(tris):
        for j in range(3):
            a, b = point_of_corner[tri[j]], point_of_corner[tri[(j + 1) % 3]]
            edges.setdefault((a, b) if a < b else (b, a), []).append(t)
    border_edges, seam_edges, locked = [0] * points, [0] * points, [False] * points
    border, seam = set(), set()

    def corner_in(t, p):
        for w in tris[t]:
            if point_of_corner[w] == p:
                return w

    for (a, b), users in edges.items():
        if len(users) == 1:
            border.add((a, b))
            border_edges[a] += 1
            border_edges[b] += 1
        elif len(users) == 2:
            t0, t1 = users
            if corner_in(t0, a) != corner_in(t1, a) or corner_in(t0, b) != corner_in(t1, b):
                seam.add((a, b))
                seam_edges[a] += 1
                seam_edges[b] += 1
        else:
            locked[a] = locked[b] = True
    corners_of = [set() for _ in range(points)]
    for tri in tris:
        for w in tri:
            corners_of[point_of_corner[w]].add(w)
    kind = [MANIFOLD] * points
    for p in range(points):
        b, s, c = border_edges[p], seam_edges[p], len(corners_of[p])
        # (A seam edge matters only at a point with two corners: one whose single
        # corner is next to a split elsewhere, as around a sphere's pole, moves freely;
        # its collapse is refused below if the corners do not match up.)
        if locked[p] or c > 2 or b not in (0, 2) or (c == 2 and (b or s != 2)):
            kind[p] = LOCKED
        elif b:
            kind[p] = BORDER
        elif c == 2:
            kind[p] = SEAM

    # Each point's quadric: the planes of its triangles by their area, and for an open
    # edge a plane through it upright to its triangle, so that the edge keeps its line.
    quadric = [[0.0] * 10 for _ in range(points)]
    for t, tri in enumerate(tris):
        pa, pb, pc = (places[point_of_corner[w]] for w in tri)
        n = _cross(_sub(pb, pa), _sub(pc, pa))
        length = math.sqrt(_dot(n, n))
        if length < 1e-20:
            continue
        unit = (n[0] / length, n[1] / length, n[2] / length)
        q = _plane_quadric(unit, -_dot(unit, pa), length / 2)
        for w in tri:
            _add(quadric[point_of_corner[w]], q)
        for j in range(3):
            a, b = point_of_corner[tri[j]], point_of_corner[tri[(j + 1) % 3]]
            if ((a, b) if a < b else (b, a)) in border:
                along = _sub(places[b], places[a])
                side = _cross(along, unit)
                size = math.sqrt(_dot(side, side))
                if size < 1e-20:
                    continue
                side = (side[0] / size, side[1] / size, side[2] / size)
                q = _plane_quadric(side, -_dot(side, places[a]), BORDER_WEIGHT * _dot(along, along))
                _add(quadric[a], q)
                _add(quadric[b], q)

    # Bones: a point's pull by each bone, from its first corner.
    pull = None
    if bones:
        pull = [None] * points
        for w, p in enumerate(point_of_corner):
            if pull[p] is None:
                j0, j1, w0 = bones[w]
                share = {j0: w0 / 255.0}
                share[j1] = share.get(j1, 0.0) + (255 - w0) / 255.0
                pull[p] = share

    stage = [FLIP_COSINE, False]

    def allowed(v, u):
        k = kind[v]
        if k == MANIFOLD:
            return True
        if k == LOCKED:
            return False
        if stage[1]:
            return True
        key = (v, u) if v < u else (u, v)
        return key in border if k == BORDER else key in seam

    def cost(v, u):
        q, r = quadric[v], quadric[u]
        error = _error(q, places[u]) + _error(r, places[u])
        if pull is not None:
            a, b = pull[v], pull[u]
            same = sum(min(share, b.get(bone, 0.0)) for bone, share in a.items())
            if same < 0.999:
                d = _sub(places[u], places[v])
                length = _dot(d, d)
                error += (1.0 - same) * length * length
        return error if error > 0.0 else 0.0

    def neighbours(p):
        out = set()
        for t in tris_of[p]:
            for w in tris[t]:
                out.add(point_of_corner[w])
        out.discard(p)
        return out

    stamp = [0] * points
    heap = []

    def seed():
        """Every edge left, both ways, into the queue."""
        found = set()
        for p in range(points):
            for n in neighbours(p) if tris_of[p] else ():
                found.add((p, n))
        heap[:] = [(cost(a, b), a, b, stamp[a], stamp[b]) for a, b in sorted(found) if allowed(a, b)]
        heapq.heapify(heap)
        waiting.clear()

    waiting = {}

    def collapse_map(v, u):
        """The corner of `u` that takes the place of each corner of `v`, or None if the
        collapse would break something."""
        shared = [t for t in tris_of[v] if t in tris_of[u]]
        if not shared:
            return None, None
        # Link condition: the points next to both are only those across the shared
        # triangles; any other would pinch the surface.
        if len(neighbours(v) & neighbours(u)) > len(shared):
            return None, None
        mapping = {}
        for t in shared:
            wv = wu = None
            for w in tris[t]:
                p = point_of_corner[w]
                if p == v:
                    wv = w
                elif p == u:
                    wu = w
            if mapping.setdefault(wv, wu) != wu:
                return None, None
        pu = places[u]
        for t in tris_of[v]:
            if t in tris_of[u]:
                continue
            tri = tris[t]
            ps = []
            for w in tri:
                if point_of_corner[w] == v:
                    if w not in mapping:
                        return None, None
                    ps.append(None)
                else:
                    ps.append(places[point_of_corner[w]])
            before = [p if p is not None else places[v] for p in ps]
            after = [p if p is not None else pu for p in ps]
            n0 = _cross(_sub(before[1], before[0]), _sub(before[2], before[0]))
            n1 = _cross(_sub(after[1], after[0]), _sub(after[2], after[0]))
            l1 = _dot(n1, n1)
            if l1 < 1e-24 or _dot(n0, n1) < stage[0] * math.sqrt(_dot(n0, n0) * l1):
                return None, None
        return mapping, shared

    live = len(tris)
    alive = [True] * len(tris)
    results = []
    goals = sorted(targets, reverse=True)

    def snapshot():
        return [w for t in range(len(tris)) if alive[t] for w in tris[t]]

    stages = list(STAGES)
    stage[:] = stages.pop(0)
    seed()
    for goal in goals:
        while live > goal and (heap or stages):
            if not heap:
                stage[:] = stages.pop(0)
                seed()
                continue
            _, v, u, sv, su = heapq.heappop(heap)
            if sv != stamp[v] or su != stamp[u] or not tris_of[v] or not tris_of[u]:
                continue
            mapping, shared = collapse_map(v, u)
            if mapping is None:
                # Not now; perhaps once something next to it has changed.
                waiting.setdefault(v, set()).add((v, u, sv, su))
                waiting.setdefault(u, set()).add((v, u, sv, su))
                continue
            for t in shared:
                alive[t] = False
                live -= 1
                for w in tris[t]:
                    tris_of[point_of_corner[w]].discard(t)
            for t in tris_of[v]:
                tris[t] = [mapping.get(w, w) if point_of_corner[w] == v else w for w in tris[t]]
                tris_of[u].add(t)
            tris_of[v] = set()
            _add(quadric[u], quadric[v])
            stamp[u] += 1
            around = sorted(neighbours(u))
            for n in around + [u]:
                for a, b, sa, sb in sorted(waiting.pop(n, ())):
                    waiting.get(b if a == n else a, set()).discard((a, b, sa, sb))
                    if sa == stamp[a] and sb == stamp[b] and tris_of[a] and tris_of[b]:
                        heapq.heappush(heap, (cost(a, b), a, b, sa, sb))
            for n in around:
                if allowed(u, n):
                    heapq.heappush(heap, (cost(u, n), u, n, stamp[u], stamp[n]))
                if allowed(n, u):
                    heapq.heappush(heap, (cost(n, u), n, u, stamp[n], stamp[u]))
        results.append(snapshot())
    # In the order the targets were given.
    by_goal = dict(zip(goals, results))
    return [by_goal[t] for t in targets]


def cached_simplify(positions, indices, targets, bones, cache):
    """`simplify`, remembered in the folder `cache` (None: not remembered) under a hash
    of the mesh, the targets and the simplifier's version."""
    if not cache:
        return simplify(positions, indices, targets, bones)
    digest = hashlib.sha256()
    digest.update(struct.pack("<3I", SIMPLIFIER_VERSION, len(positions), len(indices)))
    digest.update(b"".join(struct.pack("<3f", *p) for p in positions))
    digest.update(struct.pack(f"<{len(indices)}I", *indices))
    if bones:
        digest.update(b"".join(struct.pack("<3B", *b) for b in bones))
    digest.update(struct.pack(f"<{len(targets)}I", *targets))
    path = os.path.join(cache, digest.hexdigest() + ".lod")
    if os.path.isfile(path):
        data = open(path, "rb").read()
        count = struct.unpack_from("<I", data)[0]
        lengths = struct.unpack_from(f"<{count}I", data, 4)
        at, out = 4 + 4 * count, []
        for length in lengths:
            out.append(list(struct.unpack_from(f"<{length}I", data, at)))
            at += 4 * length
        return out
    out = simplify(positions, indices, targets, bones)
    os.makedirs(cache, exist_ok=True)
    data = struct.pack(f"<I{len(out)}I", len(out), *(len(o) for o in out))
    data += b"".join(struct.pack(f"<{len(o)}I", *o) for o in out)
    temporary = path + ".part"
    open(temporary, "wb").write(data)
    os.replace(temporary, path)
    return out


def compact(kept, columns):
    """The corners a version uses, in their original order, and its triangles renumbered:
    (new columns, new indices). `columns` are lists with one entry per original corner
    (positions, normals, ...; an empty list stays empty)."""
    used = sorted(set(kept))
    number = {w: i for i, w in enumerate(used)}
    return [[column[w] for w in used] if column else [] for column in columns], [number[w] for w in kept]


# -- Pictures --------------------------------------------------------------------------
def scaled_side(width, height, longest):
    """A picture's sides, powers of two, made to fit `longest` on its longer side and
    keeping its shape (at least 4 a side)."""
    if max(width, height) <= longest:
        return width, height
    shrink = max(width, height) // longest
    return max(4, width // shrink), max(4, height // shrink)


def shrink_picture(picture, size, colours):
    """A Pillow picture made `size` (Lanczos filtering, from the full picture each time,
    never from an already smaller one) and reduced to at most `colours` colours."""
    from PIL import Image

    if picture.size != size:
        picture = picture.resize(size, Image.LANCZOS)
    if picture.getcolors(colours) is None:
        picture = picture.quantize(colours, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).convert("RGBA")
    return picture


# -- Self-test -------------------------------------------------------------------------
def _grid_sphere(rings, segments, radius=1.0, bumps=0.0):
    """A UV sphere with a seam where u wraps (the corners there are doubled)."""
    positions, uvs, indices = [], [], []
    for r in range(rings + 1):
        phi = math.pi * r / rings
        for s in range(segments + 1):
            theta = 2 * math.pi * s / segments
            k = radius * (1.0 + bumps * math.sin(5 * theta) * math.sin(4 * phi))
            positions.append((round(k * math.sin(phi) * math.cos(theta), 6), round(k * math.cos(phi), 6), round(k * math.sin(phi) * math.sin(theta), 6)))
            uvs.append((s / segments, r / rings))
    row = segments + 1
    for r in range(rings):
        for s in range(segments):
            a, b, c, d = r * row + s, r * row + s + 1, (r + 1) * row + s, (r + 1) * row + s + 1
            if r > 0:
                indices += [a, b, c]
            if r < rings - 1:
                indices += [b, d, c]
    return positions, uvs, indices


def self_test():
    import time

    failures = []

    def check(name, ok):
        print(f"  {'ok  ' if ok else 'FAIL'} {name}")
        if not ok:
            failures.append(name)

    print("lod: self-test")
    # Settings.
    notes = []
    s = Settings("PROP_X", "props/", None, notes)
    check("defaults: no automatic versions unless asked", s.base["LodLevels"] == 0 and s.base["LodTopTriangles"] == 2000)
    check("characters have a smaller top budget", Settings("CH_X", "characters/").base["LodTopTriangles"] == 1000)
    check("a file without a folder is known by its prefix", Settings("LVL_X", "").kind == "levels")
    o = s.of({"LodLevels": 3, "LodDistances": [10, 25], "LodTriangles": 0.3, "Speed": 2, "LodTextures": "x"}, "Rock", notes)
    check("an object's properties win", o["LodLevels"] == 3 and o["LodDistances"] == [10.0, 25.0] and o["LodTriangles"] == [0.3])
    check("a wrong value is left out with a note", o["LodTextures"] == [] and any("LodTextures" in n for n in notes))
    offs = (0, 0.0, False, "", "0", "off", "Off", " no ", "false", "FALSE", None)
    ons = (1, 0.5, -1, True, "on", "yes", "1", "true", "sphere", "north gate")
    check("a switch is off for 0, an unticked box and the words off, no, false", not any(switch_on(v) for v in offs))
    check("a switch is on for anything else", all(switch_on(v) for v in ons))
    check(
        "NoAutoLod is read as a switch: the text off leaves the object automatic",
        [s.of({"NoAutoLod": v}, "Rock", notes)["NoAutoLod"] for v in ("off", "false", 0, "on", 1, True)] == [False, False, False, True, True, True],
    )
    ladder = expand(o, 256)
    check(
        "a short list goes on by the rule",
        ladder == [(0.3, 128, 255, 10.0), (0.3 * 0.25, 64, 255, 25.0), (0.3 * 0.0625, 32, 255, 50.0)],
    )
    shared = expand(dict(o, LodTextures=[0.0]), 256)
    check("a texture side of 0 (the top version's texture) stays 0", [rung[1] for rung in shared] == [0, 0, 0])
    check("targets: a share, a count, never more than there is", (target(0.25, 1000), target(300, 1000), target(5000, 1000), target(0, 1000)) == (250, 300, 1000, 1000))
    check("pictures keep their shape", scaled_side(512, 256, 128) == (128, 64) and scaled_side(64, 64, 128) == (64, 64))
    toml_path = os.path.join(os.environ.get("TMPDIR", "/tmp"), f"lod-self-test-{os.getpid()}.toml")
    open(toml_path, "w").write('[default]\nLodLevels = 2\nLodDistances = [12, 30]\n\n[props]\nLodTopTriangles = 900\n\n["PROP_X"]\nLodColours = [255, 64]\n')
    try:
        g = Settings("PROP_X", "props/", toml_path)
        check(
            "the game's file: default, then folder, then file",
            g.base["LodLevels"] == 2 and g.base["LodTopTriangles"] == 900 and g.base["LodColours"] == [255.0, 64.0],
        )
    finally:
        os.remove(toml_path)

    # The simplifier on a closed, bumpy sphere with a texture seam.
    positions, uvs, indices = _grid_sphere(100, 200, bumps=0.15)
    source = len(indices) // 3
    start = time.time()
    kept = simplify(positions, indices, [4000, 1000, 250])
    took = time.time() - start
    counts = [len(k) // 3 for k in kept]
    print(f"  ({source} triangles to {counts} in {took:.1f} s)")
    check("each version reaches its target", all(abs(c - t) <= 2 for c, t in zip(counts, [4000, 1000, 250])))
    again = simplify(positions, indices, [4000, 1000, 250])
    check("the same input gives the same triangles", again == kept)
    # The seam: corners on it stay corners of the seam (u = 0 and u = 1 never mix).
    ok = True
    for version in kept:
        for i in range(0, len(version), 3):
            us = [uvs[w][0] for w in version[i : i + 3]]
            if max(us) - min(us) > 0.75:
                ok = False
    check("no triangle stretches across the texture seam", ok)
    # The shape: every kept corner is a corner of the source, on the surface.
    radius = [math.sqrt(_dot(positions[w], positions[w])) for w in kept[-1]]
    check("the coarsest version keeps the size", min(radius) > 0.8 and max(radius) < 1.2)

    # An open sheet: the outline does not move.
    sheet, cols = [], 40
    for z in range(cols + 1):
        for x in range(cols + 1):
            sheet.append((x / cols, 0.02 * math.sin(x * 0.7) * math.cos(z * 0.5), z / cols))
    tri = []
    for z in range(cols):
        for x in range(cols):
            a = z * (cols + 1) + x
            tri += [a, a + cols + 1, a + 1, a + 1, a + cols + 1, a + cols + 2]
    flat = simplify(sheet, tri, [200])[0]
    edge_points = {w for w in flat if sheet[w][0] in (0.0, 1.0) or sheet[w][2] in (0.0, 1.0)}
    corners = {0, cols, cols * (cols + 1), (cols + 1) ** 2 - 1}
    area = 0.0
    for i in range(0, len(flat), 3):
        a, b, c = (sheet[w] for w in flat[i : i + 3])
        area += abs((b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])) / 2
    check("an open sheet keeps its corners and its area", corners <= edge_points and abs(area - 1.0) < 1e-6)

    # Bones: two halves on different bones; nothing kept mixes them.
    bones = [(0, 1, 255) if p[1] >= 0 else (1, 0, 255) for p in positions]
    boned = simplify(positions, indices, [500], bones)[0]
    check("a boned mesh keeps its own weights", len(boned) // 3 <= 502 and all(bones[w] in ((0, 1, 255), (1, 0, 255)) for w in boned))
    example_checks(check)
    print("lod: " + ("all passed" if not failures else f"{len(failures)} failed"))
    return not failures


def example_checks(check):
    """Converts examples/auto-lod's model twice (once without the cache, once filling it,
    once from it) and checks what the converter wrote: the same bytes each time, each
    version's triangles within a tenth of its target, its texture at its size and with
    no more than its colours (as assets/lod.toml and the objects' properties ask)."""
    import contextlib, importlib.util, io, shutil, tempfile

    here = os.path.dirname(os.path.abspath(__file__))
    example = os.path.join(here, "..", "examples", "auto-lod", "assets")
    model = os.path.join(example, "props", "PROP_Statue.glb")
    if not os.path.isfile(model):
        print("  (examples/auto-lod is not here: its checks skipped)")
        return
    try:
        import PIL  # noqa: F401
    except ImportError:
        print("  (Pillow is not installed: the example's checks skipped)")
        return
    sys.path.insert(0, here)
    import gltf2scene, qoi

    spec = importlib.util.spec_from_file_location("build_report", os.path.join(here, "build-report.py"))
    report = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(report)
    work = tempfile.mkdtemp(prefix="lod-check-")
    try:
        made = []
        for run, cache in enumerate((None, os.path.join(work, "cache"), os.path.join(work, "cache"))):
            folder = os.path.join(work, str(run), "props")
            os.makedirs(folder)
            options = {"lod-settings": os.path.join(example, "lod.toml")}
            if cache:
                options["lod-cache"] = cache
            with contextlib.redirect_stdout(io.StringIO()):
                gltf2scene.convert(model, folder, prefix="props/", options=options)
            made.append({name: open(os.path.join(folder, name), "rb").read() for name in sorted(os.listdir(folder))})
        check("the example converts to the same bytes every time, with or without the cache", made[0] == made[1] == made[2])
        folder = os.path.join(work, "0", "props")
        lods = report.scene_lods(os.path.join(folder, "PROP_Statue.scn"))
        statue = [(v[1], v[3], v[4]) for v in lods.get("Statue", [])]
        wanted = [(2000, "256x256", 0.0), (500, "128x128", 8.0), (160, "64x64", 16.0), (40, "32x32", 30.0)]
        check(
            "the statue: top version and three more at their targets, texture sizes and distances",
            len(statue) == 4 and all(t <= goal * 1.1 + 2 and t > 0 and size == [side] and d == at for (t, size, d), (goal, side, at) in zip(statue, wanted)),
        )
        column = [(v[1], v[4]) for v in lods.get("Column", [])]
        check("the column: made by hand kept, one more made", len(column) == 3 and column[0] == (3840, 0.0) and column[1] == (128, 10.0) and column[2][0] <= 40 and column[2][1] == 20.0)
        colours = []
        for n in range(4):
            width, height, found = qoi.colours(made[0][f"PROP_Statue.{n}.qoi"])
            colours.append(len(found))
        check("each version's texture keeps at most its colours (255, 255, 128, 32)", all(c <= most for c, most in zip(colours, (255, 255, 128, 32))))
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(0 if self_test() else 1)
    sys.exit(__doc__)
