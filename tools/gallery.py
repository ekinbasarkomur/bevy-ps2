#!/usr/bin/env python3
"""Builds the examples' gallery: one static web site with every example running in it.

    ./x gallery [--run] [--port=N] [--no-build | --docs] [example...]
    tools/gallery.py --self-test

It builds every example for the web (release), as `./x web <example> --release` does,
and writes a site to target/gallery/: a page with a card and a picture for each example,
and a page per example with the game running, its source code, its files, and its 3D
models in a viewer that is itself a small program built with the engine (tools/viewer).
docs/gallery.md describes the site and how it is put together.

  --run        serve the site on http://localhost:8000/ when it is built (Ctrl-C stops it)
  --port=N     ... on another port
  --no-build   do not run cargo: use what the last build left in target/ (for work on
               the pages themselves)
  --out=DIR    write the site somewhere else than target/gallery/
  --docs       only the book (docs/ as web pages, with the sidebar and the search): no
               example is built or written, which takes a second (with --run, served)
  --self-test  build the site for two examples into target/gallery-test/ and check it:
               what CI runs. Exit status 0 if every check passed.
  example...   only these examples (the others' pages are left as they are)

An example that fails to build does not stop the others: it gets a page with its code and
a line saying so, the failures are listed at the end, and the exit status is 1.

Examples that a web page cannot run (tools/matrix lists them, with the reason) are not
built: they are in the gallery with their code and files and that reason.

Needs: what `./x web` needs (cargo, Python with Pillow for examples with PNG pictures),
and Node for the thumbnails. Only Python's standard library is used here.
"""
import html, importlib.util, json, math, os, re, shutil, struct, subprocess, sys, time, wave, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import qoi

# tools/build-report.py counts video memory as the engine does; its name has a "-" in it.
_spec = importlib.util.spec_from_file_location("build_report", os.path.join(HERE, "build-report.py"))
build_report = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(build_report)

# The pages themselves, copied into the site as they are.
PAGES = ["web/gallery/index.html", "web/gallery/example.html", "web/gallery/doc.html", "web/gallery/gallery.css",
         "web/gallery/example.js", "web/gallery/highlight.js", "web/gallery/docs.css", "web/gallery/docs.js", "web/ps2.js", "web/player.js"]
# tools/matrix does not test this one on the web because it fails, which is what it is
# for; a page can run it, and the failure is the thing to see.
RUNS_ANYWAY = {"oops"}
# Files that are listed but not copied into the site: nothing on a page can show them.
NOT_COPIED = {".blend": "a Blender file: the source the .glb files beside it were exported from. Open it in Blender.",
              ".blend1": "Blender's backup of the file beside it."}
LANGUAGES = {".rs": "rust", ".toml": "toml", ".py": "python", ".md": "markdown", ".js": "javascript", ".mjs": "javascript",
             ".json": "json", ".txt": "text", ".obj": "text", ".gltf": "json", ".vsm": "text", ".sh": "shell"}


def say(text):
    print(f"gallery: {text}", flush=True)


# --- Which examples there are ------------------------------------------------------------
def skipped_on_web():
    """{example: reason} from tools/matrix: the examples a web page cannot run."""
    text = open(os.path.join(HERE, "matrix"), encoding="utf-8").read()
    block = re.search(r"declare -A SKIP_WEB=\((.*?)^\)", text, re.S | re.M)
    if not block:
        sys.exit("gallery: tools/matrix has no SKIP_WEB list any more: tools/gallery.py reads it")
    return dict(re.findall(r'\[([\w-]+)\]="([^"]*)"', block.group(1)))


def toml_value(path, heading, key):
    """The text of `key = "..."` under `[heading]` in a Cargo.toml."""
    inside = False
    for line in open(path, encoding="utf-8"):
        if line.startswith("["):
            inside = line.strip() == f"[{heading}]"
        elif inside:
            match = re.match(rf'{key}\s*=\s*"(.*)"\s*$', line)
            if match:
                return match.group(1)
    return ""


# --- Markdown, as much of it as the docs and the examples' headers use ----------------
def slug(heading):
    """A heading's anchor, made the way the docs' own links expect (GitHub's way)."""
    text = re.sub(r"`|\*|\[([^\]]*)\]\([^)]*\)", lambda m: m.group(1) or "", heading).strip().lower()
    return re.sub(r"\s", "-", re.sub(r"[^\w\s-]", "", text))


class Markdown:
    """Turns Markdown into HTML: headings, paragraphs, lists, tables, quotes, code, links.

    `link(target)` says where a link goes in the site: an address, or None for a link
    that leads nowhere here (it is then shown as plain text)."""

    def __init__(self, link):
        self.link = link
        self.anchors = {}

    def anchor(self, heading):
        """The heading's anchor; a second heading of the same name gets "-1", as on GitHub."""
        base = slug(heading)
        count = self.anchors.get(base, 0)
        self.anchors[base] = count + 1
        return base if count == 0 else f"{base}-{count}"

    def page(self, text, headings=None):
        """A whole page: its anchors are counted from nothing."""
        self.anchors = {}
        return self.render(text, headings)

    def inline(self, text):
        # Pieces that are done are set aside under a number, so that what is still to do
        # cannot touch them; a set-aside piece may hold the number of another.
        kept = []
        text = self.pieces(text, kept)
        while "\x00" in text:
            text = re.sub(r"\x00(\d+)\x00", lambda m: kept[int(m.group(1))], text)
        return text

    def pieces(self, text, kept):

        def keep(markup):
            kept.append(markup)
            return f"\x00{len(kept) - 1}\x00"

        def code(match):
            body = match.group(2)
            # A path in code (`examples/dusk`) is from the top of the repository, wherever it is written.
            address = self.link("/" + body) if re.fullmatch(r"(docs|examples)/[\w./-]+", body) else None
            shown = f"<code>{html.escape(body)}</code>"
            return keep(f'<a href="{html.escape(address)}">{shown}</a>' if address else shown)

        def link(match):
            label, target = match.group(1), match.group(2).split(' "')[0]
            address = self.link(target)
            inner = self.pieces(label, kept)
            return keep(f'<a href="{html.escape(address)}">{inner}</a>' if address else inner)

        def image(match):
            address = self.link(match.group(2))
            return keep(f'<img src="{html.escape(address)}" alt="{html.escape(match.group(1))}">' if address else html.escape(match.group(1)))

        def thumbnail(match):
            address = self.link(match.group(1))
            return keep(f'<img class="thumb" src="{html.escape(address)}" width="{match.group(2)}" alt="{html.escape(match.group(3))}" loading="lazy">'
                        if address else html.escape(match.group(3)))

        # A small picture written as HTML, to give it a width (the indexes of short pages).
        text = re.sub(r'<img src="([^"]+)" width="(\d+)" alt="([^"]*)">', thumbnail, text)
        text = re.sub(r"(`+)(.+?)\1", code, text)
        # Rust's links to items, [`Scenes::load`], arrive here as [code]: shown as the code.
        text = re.sub(r"\[(\x00\d+\x00)\](?!\()", r"\1", text)
        text = re.sub(r"!\[([^\]]*)\]\(([^)]+)\)", image, text)
        text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, text)
        text = re.sub(r"<(https?://[^>]+)>", lambda m: keep(f'<a href="{html.escape(m.group(1))}">{html.escape(m.group(1))}</a>'), text)
        # The few tags the docs write by hand pass through.
        text = re.sub(r"</?(b|i|em|strong|code|br|sub|sup|kbd)>", lambda m: keep(m.group(0)), text)
        text = html.escape(text, quote=False)
        text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", text)
        return re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<em>\1</em>", text)

    def render(self, text, headings=None):
        lines = text.replace("\t", "    ").split("\n")
        out, at = [], 0

        def blank(i):
            return i >= len(lines) or not lines[i].strip()

        def starts_block(line):
            return bool(re.match(r"\s*(```|#{1,6} |[-*+] |\d+\. |> |\|)|\s*(---+|\*\*\*+)\s*$", line))

        while at < len(lines):
            line = lines[at]
            if not line.strip():
                at += 1
                continue
            if re.match(r"\s*<!--.*-->\s*$", line):    # a mark for a tool: not for the reader
                at += 1
                continue
            fence = re.match(r"(\s*)```\s*([\w-]*)", line)
            if fence:
                indent, body = len(fence.group(1)), []
                at += 1
                while at < len(lines) and not lines[at].strip().startswith("```"):
                    body.append(lines[at][indent:] if lines[at][:indent].strip() == "" else lines[at])
                    at += 1
                at += 1
                language = {"rs": "rust", "ignore": "rust", "": "text", "sh": "shell", "bash": "shell"}.get(fence.group(2), fence.group(2))
                out.append(f'<pre class="snippet" data-language="{html.escape(language)}">{html.escape(chr(10).join(body))}</pre>')
                continue
            heading = re.match(r"(#{1,6}) +(.*?)\s*#*$", line)
            if heading:
                level, title = len(heading.group(1)), heading.group(2)
                anchor, markup = self.anchor(title), self.inline(title)
                if headings is not None:
                    headings.append((level, anchor, markup))
                out.append(f'<h{level} id="{anchor}">{markup}</h{level}>')
                at += 1
                continue
            if re.match(r"\s*(---+|\*\*\*+)\s*$", line):
                out.append("<hr>")
                at += 1
                continue
            if line.lstrip().startswith("|") and at + 1 < len(lines) and re.match(r"\s*\|?[\s:|-]+\|[\s:|-]*$", lines[at + 1]):
                cells = lambda row: [c.strip() for c in re.split(r"(?<!\\)\|", row.strip().strip("|"))]
                out.append('<div class="table"><table><thead><tr>' + "".join(f"<th>{self.inline(c)}</th>" for c in cells(line)) + "</tr></thead><tbody>")
                at += 2
                while at < len(lines) and lines[at].lstrip().startswith("|"):
                    out.append("<tr>" + "".join(f"<td>{self.inline(c)}</td>" for c in cells(lines[at])) + "</tr>")
                    at += 1
                out.append("</tbody></table></div>")
                continue
            if line.lstrip().startswith(">"):
                body = []
                while at < len(lines) and lines[at].lstrip().startswith(">"):
                    body.append(re.sub(r"^\s*> ?", "", lines[at]))
                    at += 1
                out.append(f"<blockquote>{self.render(chr(10).join(body))}</blockquote>")
                continue
            item = re.match(r"(\s*)([-*+]|\d+\.) +", line)
            if item:
                # A list: items at this indent; what is indented under an item belongs to it.
                indent, ordered = len(item.group(1)), item.group(2)[0].isdigit()
                out.append("<ol>" if ordered else "<ul>")
                while at < len(lines):
                    start = re.match(r"(\s*)([-*+]|\d+\.) +", lines[at])
                    if not start or len(start.group(1)) != indent:
                        break
                    width = len(start.group(0))
                    body = [lines[at][width:]]
                    at += 1
                    while at < len(lines):
                        if blank(at):
                            # A blank line ends the item unless more of it follows, indented.
                            if at + 1 < len(lines) and lines[at + 1].startswith(" " * (indent + 2)) and lines[at + 1].strip():
                                body.append("")
                                at += 1
                                continue
                            break
                        if len(lines[at]) - len(lines[at].lstrip()) <= indent and starts_block(lines[at]):
                            break
                        body.append(lines[at][min(width, len(lines[at]) - len(lines[at].lstrip())):])
                        at += 1
                    inner = self.render("\n".join(body))
                    # An item of one paragraph is shown without the paragraph's space.
                    if inner.count("<p>") == 1 and inner.startswith("<p>") and inner.endswith("</p>"):
                        inner = inner[3:-4]
                    out.append(f"<li>{inner}</li>")
                    while blank(at) and at < len(lines):
                        at += 1
                out.append("</ol>" if ordered else "</ul>")
                continue
            if re.match(r"\s*</?(p|div|table|tr|td|th|img|details|summary|a|picture|source|h\d)\b", line):
                # A block written as HTML (the README's picture tables): its text only.
                body = []
                while at < len(lines) and lines[at].strip():
                    body.append(lines[at])
                    at += 1
                plain = re.sub(r"<[^>]+>", " ", " ".join(body)).strip()
                if plain:
                    out.append(f"<p>{self.inline(plain)}</p>")
                continue
            body = [line.strip()]
            at += 1
            while at < len(lines) and lines[at].strip() and not starts_block(lines[at]):
                body.append(lines[at].strip())
                at += 1
            out.append(f"<p>{self.inline(' '.join(body))}</p>")
        return "\n".join(out)


def site_link(here, examples, docs, root=""):
    """The link function for a Markdown text that lives in the repository's folder `here`
    ("docs", "" for the top, "examples/<name>"), for a page that is `root` ("", "../")
    below the site's top level. `docs` has the book's pages (see doc_sources)."""

    def link(target):
        if re.match(r"(https?:|mailto:)", target):
            return target
        path, _, anchor = target.partition("#")
        anchor = "#" + anchor if anchor else ""
        if not path:
            return anchor or None
        # Text like `docs/models.md` in a header names a path from the top; a link is
        # relative to its own file.
        if path.startswith("/"):
            whole = os.path.normpath(path[1:]).replace(os.sep, "/")
        else:
            whole = os.path.normpath(path if re.match(r"(docs|examples)/", path) and here != "docs" else os.path.join(here, path)).replace(os.sep, "/")
        parts = whole.split("/")
        if whole == "README.md":
            # The repository's front page: its list of examples is the gallery.
            return f"{root}index.html"
        if whole.endswith(".md") and parts[0] == "docs" and whole[5:-3] in docs:
            return f"{root}docs/{doc_file(whole[5:-3])}{anchor}"
        if whole.endswith(".md") and len(parts) == 1 and whole[:-3] in docs:
            return f"{root}docs/{doc_file(whole[:-3])}{anchor}"
        if parts[0] == "docs" and len(parts) >= 3 and os.path.isfile(os.path.join(ROOT, whole)):
            return root + whole
        if parts[0] == "examples" and len(parts) >= 2 and parts[1] in examples:
            inside = "/".join(parts[2:]).rstrip("/")
            if inside and os.path.isfile(os.path.join(ROOT, whole)):
                return f"{root}example.html?example={parts[1]}&file={inside}"
            return f"{root}example.html?example={parts[1]}"
        return None

    return link


# --- Pictures ---------------------------------------------------------------------------
def qoi_pixels(data):
    """(width, height, bytes of RGBA) of a QOI file (https://qoiformat.org)."""
    if data[:4] != b"qoif" or len(data) < 22:
        raise ValueError("not a QOI file")
    width, height = struct.unpack_from(">II", data, 4)
    seen = [(0, 0, 0, 0)] * 64
    r, g, b, a = 0, 0, 0, 255
    out = bytearray()
    at, end, total = 14, len(data) - 8, width * height * 4
    while len(out) < total and at < end:
        op = data[at]
        at += 1
        run = 1
        if op == 0xFE:
            r, g, b = data[at], data[at + 1], data[at + 2]
            at += 3
        elif op == 0xFF:
            r, g, b, a = data[at], data[at + 1], data[at + 2], data[at + 3]
            at += 4
        elif op < 0x40:
            r, g, b, a = seen[op]
        elif op < 0x80:
            r, g, b = (r + (op >> 4 & 3) - 2) & 255, (g + (op >> 2 & 3) - 2) & 255, (b + (op & 3) - 2) & 255
        elif op < 0xC0:
            dg, second = (op & 63) - 32, data[at]
            at += 1
            r, g, b = (r + dg + (second >> 4) - 8) & 255, (g + dg) & 255, (b + dg + (second & 15) - 8) & 255
        else:
            run = (op & 63) + 1
        seen[(r * 3 + g * 5 + b * 7 + a * 11) % 64] = (r, g, b, a)
        out += bytes((r, g, b, a)) * run
    out = out[:total] + bytes(total - len(out))
    return width, height, bytes(out)


def png_bytes(width, height, rgba):
    """A PNG file of 8-bit RGBA pixels."""

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    rows = b"".join(b"\0" + rgba[y * width * 4 : (y + 1) * width * 4] for y in range(height))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


def png_rows(data):
    """(width, height, channels, rows) of a PNG file with 8 bits a channel and no
    interlacing, which is what tools/gallery-shot.mjs and png_bytes write."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG file")
    at, packed, head = 8, b"", None
    while at < len(data):
        length, kind = struct.unpack_from(">I4s", data, at)
        body = data[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            head = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            packed += body
        at += 12 + length
    width, height, depth, colour, _, _, interlace = head
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colour]
    if depth != 8 or interlace:
        raise ValueError("only 8-bit PNG files without interlacing are read")
    raw, stride, rows, previous = zlib.decompress(packed), width * channels, [], bytearray(width * channels)
    for y in range(height):
        kind = raw[y * (stride + 1)]
        row = bytearray(raw[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        for i in range(stride):
            left = row[i - channels] if i >= channels else 0
            up, corner = previous[i], previous[i - channels] if i >= channels else 0
            if kind == 1:
                row[i] = (row[i] + left) & 255
            elif kind == 2:
                row[i] = (row[i] + up) & 255
            elif kind == 3:
                row[i] = (row[i] + (left + up) // 2) & 255
            elif kind == 4:
                p = left + up - corner
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - corner)
                row[i] = (row[i] + (left if pa <= pb and pa <= pc else up if pb <= pc else corner)) & 255
        rows.append(bytes(row))
        previous = row
    return width, height, channels, rows


def png_header(data):
    """What a PNG file says of itself, without reading its pixels."""
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        return None
    width, height, depth, colour = struct.unpack_from(">IIBB", data, 16)
    kind = {0: "grey", 2: "red, green, blue", 3: "a palette", 4: "grey with alpha", 6: "red, green, blue, alpha"}.get(colour, "?")
    return width, height, f"{depth} bits a channel, {kind}"


# --- Scene files ------------------------------------------------------------------------
def read_scene(data):
    """What a .scn file holds (format: crates/bevy_ps2/src/scene.rs), for the figures
    shown beside a model and for where the viewer's camera goes."""
    magic, version, n_textures, n_materials, n_meshes, n_objects, n_animations, n_armatures = struct.unpack_from("<4s7H", data, 0)
    if magic != b"P2SC":
        raise ValueError("not a scene file")
    at = 18

    def text():
        nonlocal at
        value = data[at + 1 : at + 1 + data[at]].decode("utf-8", "replace")
        at += 1 + data[at]
        return value

    textures = []
    for _ in range(n_textures):
        textures.append(text())
        at += 1
    materials = []
    for _ in range(n_materials):
        r, g, b, a, texture, flags, _cutoff = struct.unpack_from("<4BhBB", data, at)
        materials.append({"texture": texture, "unlit": bool(flags & 1), "double_sided": bool(flags & 2), "alpha": ("opaque", "cut-out", "blend", "?")[flags >> 2 & 3]})
        at += 8
    meshes = []
    for _ in range(n_meshes):
        material, corners, triangles, has = struct.unpack_from("<HHHB", data, at)
        at += 12
        positions = struct.unpack_from(f"<{corners * 3}f", data, at)
        per_corner = 12 + (12 if has & 1 else 0) + (8 if has & 2 else 0) + (4 if has & 4 else 0) + (4 if has & 8 else 0)
        at += corners * per_corner + triangles * 6
        meshes.append({"material": material, "corners": corners, "triangles": triangles, "has": has, "positions": positions})
    objects = []
    for _ in range(n_objects):
        name = text()
        parent, first, count, kind, _armature = struct.unpack_from("<hHHBB", data, at)
        at += 8
        numbers = struct.unpack_from("<14f", data, at)
        at += 56
        properties = []
        n_properties = data[at]
        at += 1
        for _ in range(n_properties):
            key = text()
            if data[at] == 0:
                at += 5
            else:
                at += 1
                text()
            properties.append(key)
        objects.append({"name": name, "parent": parent, "first": first, "count": count, "kind": kind,
                        "position": numbers[0:3], "rotation": numbers[3:7], "scale": numbers[7:10], "properties": properties})
    animations = []
    for _ in range(n_animations):
        name = text()
        length, channels = struct.unpack_from("<fH", data, at)
        at += 6
        for _ in range(channels):
            _object, what, _step, keys = struct.unpack_from("<HBBH", data, at)
            at += 6 + keys * 4 + keys * 4 * (4 if what == 1 else 3)
        animations.append({"name": name, "seconds": round(length, 2)})
    bones = 0
    for _ in range(n_armatures):
        (count,) = struct.unpack_from("<H", data, at)
        at += 2 + count * 66
        bones += count
    return {"version": version, "textures": textures, "materials": materials, "meshes": meshes, "objects": objects,
            "animations": animations, "armatures": n_armatures, "bones": bones}


def placed(objects):
    """Each object's place in the world as (3x3 matrix rows, position): its own position,
    rotation and scale under its parents'."""
    world = []
    for thing in objects:
        x, y, z, w = thing["rotation"]
        sx, sy, sz = thing["scale"]
        rows = [[(1 - 2 * (y * y + z * z)) * sx, (2 * (x * y - z * w)) * sy, (2 * (x * z + y * w)) * sz],
                [(2 * (x * y + z * w)) * sx, (1 - 2 * (x * x + z * z)) * sy, (2 * (y * z - x * w)) * sz],
                [(2 * (x * z - y * w)) * sx, (2 * (y * z + x * w)) * sy, (1 - 2 * (x * x + y * y)) * sz]]
        position = list(thing["position"])
        if 0 <= thing["parent"] < len(world):
            above, origin = world[thing["parent"]]
            rows, position = ([[sum(above[i][k] * rows[k][j] for k in range(3)) for j in range(3)] for i in range(3)],
                              [sum(above[i][k] * position[k] for k in range(3)) + origin[i] for i in range(3)])
        world.append((rows, position))
    return world


def scene_figures(path, folder):
    """The figures the page shows beside a model, and the viewer's `viewer.txt` numbers."""
    scene = read_scene(open(path, "rb").read())
    low, high = [math.inf] * 3, [-math.inf] * 3
    points = []
    for thing, (rows, origin) in zip(scene["objects"], placed(scene["objects"])):
        if thing["kind"] != 1:
            continue
        for mesh in scene["meshes"][thing["first"] : thing["first"] + thing["count"]]:
            p = mesh["positions"]
            for i in range(0, len(p), 3):
                point = [rows[k][0] * p[i] + rows[k][1] * p[i + 1] + rows[k][2] * p[i + 2] + origin[k] for k in range(3)]
                points.append(point)
                for k in range(3):
                    low[k], high[k] = min(low[k], point[k]), max(high[k], point[k])
    if points:
        middle = [(low[k] + high[k]) / 2 for k in range(3)]
        radius = max(math.dist(point, middle) for point in points)
    else:
        middle, radius = [0.0, 0.0, 0.0], 0.0
    kinds = [sum(1 for thing in scene["objects"] if thing["kind"] == kind) for kind in range(5)]
    textures, blocks = [], 0
    for name in scene["textures"]:
        file = os.path.join(folder, name)
        if os.path.isfile(file):
            size, kind, taken, _ = build_report.texture(file)
            textures.append({"path": name, "size": size, "stored": kind, "vram_kb": -(-taken // 4)})
            blocks += taken
        else:
            textures.append({"path": name, "size": "missing", "stored": "", "vram_kb": 0})
    return {
        "objects": len(scene["objects"]), "with_mesh": kinds[1], "empties": kinds[0], "cameras": kinds[2], "suns": kinds[3], "point_lights": kinds[4],
        "meshes": len(scene["meshes"]), "materials": len(scene["materials"]),
        "triangles": sum(mesh["triangles"] for mesh in scene["meshes"]), "corners": sum(mesh["corners"] for mesh in scene["meshes"]),
        "vertex_colours": any(mesh["has"] & 4 for mesh in scene["meshes"]),
        "baked": any(material["unlit"] for material in scene["materials"]),
        "see_through": sorted({material["alpha"] for material in scene["materials"]} - {"opaque"}),
        "textures": textures, "texture_vram_kb": -(-blocks // 4),
        "animations": scene["animations"], "armatures": scene["armatures"], "bones": scene["bones"],
        "properties": sorted({key for thing in scene["objects"] for key in thing["properties"]}),
        "size_m": [round(high[k] - low[k], 2) if points else 0 for k in range(3)],
        "view": " ".join(f"{value:.4f}" for value in middle + [radius]),
    }


# --- One example ------------------------------------------------------------------------
def header_of(source):
    """The `//!` lines at the top of a Rust file, as the Markdown they are."""
    lines = []
    for line in source.split("\n"):
        if line.startswith("//!"):
            lines.append(line[4:] if line.startswith("//! ") else line[3:])
        elif line.strip():
            break
    return "\n".join(lines)


def tags_of(name, description, sources, files, reason):
    code = "\n".join(sources)
    uses = lambda pattern: re.search(pattern, code) is not None
    tags = []
    if uses(r"\b(Mesh3d|Camera3d|Scenes)\b"):
        tags.append("3D")
    elif uses(r"\b(Quad|Sprite|TileMap|Text|Camera2d)\b") or uses(r"\bps2_gs::"):
        tags.append("2D")
    else:
        tags.append("no picture")
    if uses(r"\b(Audio|SoundEmitter)\b|\bps2_audio::"):
        tags.append("sound")
    if uses(r"\b(Gamepad|Actions|ActionMap)\b|\bps2_pad::"):
        tags.append("input")
    if uses(r"\b(Saves|SaveData|Autosave)\b"):
        tags.append("saves")
    if any(file.endswith((".glb", ".gltf")) for file in files):
        tags.append("Blender")
    if re.match(r"A measuring program", description) or "measuring program" in (reason or ""):
        tags.append("measuring program")
    return tags


def describe_file(path, relative, site_folder, built_folder, group):
    """One entry of an example's file list: what kind of file it is, where the page finds
    it, and what there is to say about it. May write a preview picture into the site."""
    size = os.path.getsize(path)
    extension = os.path.splitext(relative)[1].lower()
    entry = {"path": relative, "size": size, "group": group}
    where = ("run/" if group == "built" else "files/") + relative
    if extension in NOT_COPIED:
        entry.update(kind="other", note=NOT_COPIED[extension])
        return entry
    entry["url"] = where
    data = open(path, "rb").read()
    if extension == ".qoi":
        width, height, rgba = qoi_pixels(data)
        preview = os.path.join(site_folder, "preview", group, relative + ".png")
        os.makedirs(os.path.dirname(preview), exist_ok=True)
        open(preview, "wb").write(png_bytes(width, height, rgba))
        shown, stored, blocks, too_large = build_report.texture(path)
        colours = len(qoi.colours(data)[2])
        entry.update(kind="image", picture=f"preview/{group}/{relative}.png", width=width, height=height, colours=colours,
                     details=[["format", "QOI, the picture format the engine reads (crates/ps2-image)"], ["size", f"{shown} pixels"],
                              ["colours", f"{colours}"],
                              ["on the console", "an 8-bit palette texture" if stored == "palette" else "a 32-bit texture (more than 256 colours)"],
                              ["video memory", f"{-(-blocks // 4)} KB"]] + ([["note", "larger than the largest texture the engine loads"]] if too_large else []))
    elif extension in (".png", ".jpg", ".jpeg", ".bmp", ".gif"):
        entry.update(kind="image", picture=where, details=[["format", extension[1:].upper()]])
        head = png_header(data)
        if head:
            entry.update(width=head[0], height=head[1])
            entry["details"] += [["size", f"{head[0]}x{head[1]} pixels"], ["stored as", head[2]]]
        if group == "source" and relative.startswith("assets/"):
            entry["details"].append(["in the build", "converted to a .qoi file of at most 255 colours (tools/assets.py); see it under built/"])
    elif extension == ".wav":
        entry.update(kind="sound", details=[["format", "WAV"]])
        try:
            with wave.open(path, "rb") as sound:
                seconds = sound.getnframes() / sound.getframerate()
                entry["details"] += [["length", f"{seconds:.2f} s"], ["samples a second", f"{sound.getframerate():,}"],
                                     ["channels", "one (mono)" if sound.getnchannels() == 1 else f"{sound.getnchannels()}"], ["bits a sample", f"{sound.getsampwidth() * 8}"]]
        except (wave.Error, EOFError):
            entry["details"].append(["note", "not a WAV file Python's reader understands"])
    elif extension == ".scn":
        entry.update(kind="model", scene=relative, figures=scene_figures(path, built_folder))
    elif extension in (".glb", ".gltf") and relative.startswith("assets/"):
        # What Blender exported. The game loads the .scn the build makes of it, and that
        # is what the viewer shows.
        scene = os.path.splitext(relative[len("assets/") :])[0] + ".scn"
        if os.path.isfile(os.path.join(built_folder, scene)):
            entry.update(kind="model", scene=scene, figures=scene_figures(os.path.join(built_folder, scene), built_folder), source=True)
        else:
            entry.update(kind="other", note="A scene exported from Blender. It is shown in 3D once the example is built.")
    else:
        try:
            text = data.decode("utf-8")
            is_text = "\0" not in text
        except UnicodeDecodeError:
            is_text = False
        if is_text:
            entry.update(kind="code", language=LANGUAGES.get(extension, "text"), lines=text.count("\n") + (0 if text.endswith("\n") or not text else 1))
        else:
            entry.update(kind="other", note="A file of bytes.", hex=data[:256].hex())
    return entry


def files_under(folder):
    for root, folders, names in os.walk(folder):
        folders[:] = sorted(f for f in folders if not f.startswith(".") and f != "target")
        for name in sorted(names):
            if not name.startswith("."):
                yield os.path.relpath(os.path.join(root, name), folder).replace(os.sep, "/")


def guide_for(name, header, docs, readme):
    """The guide page for an example: the one its header names, or else the one README's
    feature table names in the example's row."""
    for found in re.findall(r"docs/([\w-]+)\.md", header):
        if found in docs:
            return found
    for row in readme.split("\n"):
        if f"`examples/{name}`" in row:
            for found in re.findall(r"\(docs/([\w-]+)\.md", row):
                if found in docs:
                    return found
    # Or else the guide that speaks of the example most.
    most = max(GUIDES & set(docs), key=lambda page: (mentions(page, name), page), default=None)
    return most if most and mentions(most, name) else None


# The pages of docs/ that are guides to one subject (the others are lists and overviews).
GUIDES = {"2d", "assets", "audio", "BLENDER", "camera", "collision", "debugging", "disc-images", "display", "effects", "first-game",
          "input", "levels", "lighting", "models", "performance", "physics-trial", "saves", "tiles", "time", "ui", "testing"}
_texts = {}


def mentions(page, name):
    if page not in _texts:
        _texts[page] = open(os.path.join(ROOT, "docs", f"{page}.md"), encoding="utf-8").read()
    return len(re.findall(rf"examples/{re.escape(name)}\b", _texts[page]))


def run(command, log=None, **more):
    """Runs a command; its output goes to the log file, or is returned."""
    if log:
        with open(log, "w") as out:
            return subprocess.run(command, cwd=ROOT, stdout=out, stderr=subprocess.STDOUT, **more).returncode
    done = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **more)
    return done.returncode, done.stdout


def build_example(name, site, build, logs):
    """Builds one example for the web and puts what a page needs to run it in the site's
    examples/<name>/run/. Returns None, or a sentence on why there is nothing to run."""
    target = os.path.join(site, "examples", name, "run")
    if build:
        log = os.path.join(logs, f"{name}.log")
        if run(["./x", "web", name, "--release"], log=log) != 0:
            shutil.rmtree(target, ignore_errors=True)
            tail = open(log, errors="replace").read().strip().split("\n")[-12:]
            return "It did not build: " + " / ".join(line.strip() for line in tail if line.strip())[-600:]
    made = os.path.join(ROOT, "target", "web", "release")
    if not os.path.isfile(os.path.join(made, f"{name}.wasm")):
        shutil.rmtree(target, ignore_errors=True)
        return "It has not been built yet (the gallery was made with --no-build)."
    shutil.rmtree(target, ignore_errors=True)
    assets = os.path.join(ROOT, "target", "assets", name)
    if os.path.isdir(assets):
        shutil.copytree(assets, target)
    os.makedirs(target, exist_ok=True)
    for kind in ("wasm", "files.json", "memory.json"):
        shutil.copy2(os.path.join(made, f"{name}.{kind}"), target)
    return None


def build_viewer(site, build, logs):
    """The model viewer (tools/viewer), built for the web like a game."""
    if build:
        # The same flags as `./x web`, the builder's paths remapped included (see `x`).
        home = os.path.expanduser("~")
        cargo_home = os.environ.get("CARGO_HOME", os.path.join(home, ".cargo"))
        sysroot = subprocess.run(["rustc", "--print", "sysroot"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
        remap = [f"--remap-path-prefix={home}=/home", f"--remap-path-prefix={cargo_home}=/cargo",
                 f"--remap-path-prefix={sysroot}=/rustc", f"--remap-path-prefix={ROOT}=/bevy-ps2"]
        flags = remap + ["-C", "link-arg=-zstack-size=131072", "-C", "link-arg=--max-memory=1073741824"]
        environment = dict(os.environ, CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
        log = os.path.join(logs, "viewer.log")
        if run(["cargo", "rustc", "-p", "viewer", "--release", "--lib", "--crate-type", "cdylib", "--target", "wasm32-unknown-unknown"], log=log, env=environment) != 0:
            return False
    made = os.path.join(ROOT, "target", "wasm32-unknown-unknown", "release", "viewer.wasm")
    if not os.path.isfile(made):
        return False
    os.makedirs(os.path.join(site, "viewer"), exist_ok=True)
    shutil.copy2(made, os.path.join(site, "viewer", "viewer.wasm"))
    return True


def shoot(wasm, picture, *options):
    """Runs tools/gallery-shot.mjs; returns what it reports, or None if it failed."""
    code, output = run(["node", "tools/gallery-shot.mjs", wasm, picture, *options])
    try:
        return json.loads(output.strip().split("\n")[-1]) if code == 0 else None
    except ValueError:
        return None


def make_example(name, site, reason, failure, docs, readme, examples):
    """Writes examples/<name>/ in the site (all but run/, which build_example made) and
    returns the example's line of the gallery's list."""
    source = os.path.join(ROOT, "examples", name)
    folder = os.path.join(site, "examples", name)
    built = os.path.join(folder, "run")
    for stale in ("files", "preview"):
        shutil.rmtree(os.path.join(folder, stale), ignore_errors=True)
    os.makedirs(folder, exist_ok=True)
    runs = os.path.isfile(os.path.join(built, f"{name}.wasm"))

    entries, sources = [], []
    for relative in files_under(source):
        path = os.path.join(source, relative)
        entry = describe_file(path, relative, folder, built, "source")
        if "url" in entry:
            os.makedirs(os.path.dirname(os.path.join(folder, entry["url"])), exist_ok=True)
            shutil.copy2(path, os.path.join(folder, entry["url"]))
        if relative.endswith(".rs"):
            sources.append(open(path, encoding="utf-8", errors="replace").read())
        entries.append(entry)
    # Code first, in the order a reader wants it: the library, its other files, the rest.
    rank = lambda e: (0 if e["path"] == "src/lib.rs" else 1 if e["path"].startswith("src/") and e["path"] != "src/main.rs" else 2 if e["path"] == "src/main.rs" else 3 if e["path"] == "Cargo.toml" else 4)
    entries.sort(key=lambda e: (rank(e), e["path"]))
    if runs:
        listed = json.load(open(os.path.join(built, f"{name}.files.json")))
        for relative in listed:
            entries.append(describe_file(os.path.join(built, relative), relative, folder, built, "built"))

    lib = os.path.join(source, "src", "lib.rs")
    header = header_of(open(lib, encoding="utf-8").read()) if os.path.isfile(lib) else ""
    description = toml_value(os.path.join(source, "Cargo.toml"), "package", "description") or header.split("\n")[0]
    markdown = Markdown(site_link(f"examples/{name}", examples, docs))
    guide = guide_for(name, header, docs, readme)

    thumb, shot = None, None
    if runs:
        picture = os.path.join(folder, "thumb.png")
        wasm = os.path.join(built, f"{name}.wasm")
        note = os.path.join(folder, "thumb.json")
        # The picture is kept for as long as the program and its files stay the same.
        stamp = 0
        for relative in sorted(files_under(built)):
            stamp = zlib.crc32(open(os.path.join(built, relative), "rb").read(), zlib.crc32(relative.encode(), stamp))
        if os.path.isfile(note):
            shot = json.load(open(note))
        if not shot or shot.get("stamp") != stamp:
            if os.path.isfile(picture):
                os.remove(picture)
            # On to the example's result, to learn whether it stops by itself and when.
            shot = shoot(wasm, picture, "--result")
            if shot:
                shot.pop("printed", None)
                shot["stamp"] = stamp
                json.dump(shot, open(note, "w"))
        if shot and shot["width"] and shot["colours"] > 1 and os.path.isfile(picture):
            thumb = {"url": f"examples/{name}/thumb.png", "wide": shot["wide"], "frame": shot["frame"]}

    tags = tags_of(name, description, sources, [e["path"] for e in entries], reason)
    # The code that draws may be in a crate the example uses, not in the example.
    if shot and shot["width"] and "no picture" in tags:
        tags.remove("no picture")
    info = {
        "name": name, "description": description, "tags": tags,
        "runs": runs, "why_not": None if runs else (failure or f"This example is not run on a web page. The reason tools/matrix gives: {reason}. Its code and files are below." if reason or failure else "It was not built."),
        "failed": bool(failure) and failure.startswith("It did not build"),
        "picture": bool(shot and shot["width"]),
        # An example that stops by itself when its checks have run: the frame it stopped at.
        "ends": shot["frames"] if shot and shot.get("ended") else None,
        "header": markdown.render(header), "guide": {"page": guide, "title": docs[guide], "url": f"docs/{doc_file(guide)}"} if guide else None,
        "files": entries,
    }
    json.dump(info, open(os.path.join(folder, "info.json"), "w"), indent=1)
    return {key: info[key] for key in ("name", "description", "tags", "runs", "why_not", "failed")} | {"thumb": thumb}


# --- The guides: docs/ as a documentation site ---------------------------------------------
# Every page of docs/ (and the few files outside it that the contents list) becomes a whole
# HTML page of its own in docs/ of the site, with the sidebar, the page's headings and the
# links to the pages before and after it written into it: it reads without a script. The
# script (web/gallery/docs.js) adds the search, the code colours and the copy buttons.
DOC_STYLES = ["web/gallery/docs.css", "web/gallery/docs.js"]


def doc_file(key):
    """Where a page is in the site's docs/: docs/README.md is the book's home page."""
    return "index.html" if key == "README" else f"{key}.html"


def doc_sources():
    """{key: path from the top of the repository} for every page of the book: each .md in
    docs/ and its folders (key: its path there without .md), and each file outside docs/
    that docs/README.md lists in its contents (key: its name without .md). docs/reports/
    is left out: its reports are working notes for one decision, not pages of the book."""
    sources = {}
    for relative in files_under(os.path.join(ROOT, "docs")):
        if relative.endswith(".md") and not relative.startswith("reports/"):
            sources[relative[:-3]] = f"docs/{relative}"
    readme = open(os.path.join(ROOT, "docs", "README.md"), encoding="utf-8").read()
    for target in re.findall(r"^\|\s*\[[^\]]+\]\(\.\./([\w.-]+\.md)\)", readme, re.M):
        if target != "README.md" and os.path.isfile(os.path.join(ROOT, target)) and target[:-3] not in sources:
            sources[target[:-3]] = target
    return sources


def doc_book(keys):
    """The book's contents. Returns (contents, folders).

    `contents`, from docs/README.md: a `##` heading with a table under it is a category,
    and each row of the table that links to a page is a page, in reading order:
    [(category, [(key, title, description)])]. A page in a folder whose row follows another
    page's is a chapter of that page (see `nested`).

    `folders`: a folder with an index of its own (docs/examples/: the small games' pages)
    is listed in docs/README.md by its index alone (examples/README.md), and the index
    says what is in it the same way: each `##` heading with a table is a sub-category, each
    row a page of the folder. {the index's key: [(sub-category, [(key, title, description)])]}.

    Pages neither lists are put at the end of `contents` under "More pages"."""
    groups, category, listed = [], None, set()
    for line in open(os.path.join(ROOT, "docs", "README.md"), encoding="utf-8"):
        heading = re.match(r"## +(.*?)\s*$", line)
        if heading:
            category = heading.group(1)
            continue
        row = re.match(r"\|\s*\[([^\]]+)\]\(([^)#\s]+)[^)]*\)\s*\|(.*?)\|?\s*$", line)
        if not row or not category:
            continue
        whole = os.path.normpath(os.path.join("docs", row.group(2))).replace(os.sep, "/")
        key = whole[5:-3] if whole.startswith("docs/") else whole[:-3]
        if not whole.endswith(".md") or key not in keys or key in listed:
            continue
        if not groups or groups[-1][0] != category:
            groups.append((category, []))
        groups[-1][1].append((key, row.group(1).strip(), row.group(3).strip()))
        listed.add(key)
    folders = {}
    for _, pages in groups:
        for index, _, _ in pages:
            if not index.endswith("/README"):
                continue
            inside, category = [], None
            for line in open(os.path.join(ROOT, "docs", index + ".md"), encoding="utf-8"):
                heading = re.match(r"## +(.*?)\s*$", line)
                if heading:
                    category = heading.group(1)
                    continue
                row = re.match(r"\|\s*\[([^\]]+)\]\(([\w.-]+)\.md\)\s*\|([^|]*)", line)
                key = f"{index[:-7]}/{row.group(2)}" if row else None
                if not category or key not in keys or key in listed:
                    continue
                if not inside or inside[-1][0] != category:
                    inside.append((category, []))
                inside[-1][1].append((key, row.group(1).strip(), row.group(3).strip()))
                listed.add(key)
            if inside:
                folders[index] = inside
    others = sorted(key for key in keys if key not in listed)
    if others:
        groups.append(("More pages", [(key, None, "") for key in others]))
    return groups, folders


def doc_contents(keys):
    """The categories of docs/README.md with their pages (see `doc_book`)."""
    return doc_book(keys)[0]


def nested(pages, at):
    """Whether the page at `at` of a category is a chapter of the page before it: a page in
    a folder (inside/drawing.md) whose row follows a page outside it, or a chapter of the
    same folder. The sidebar shows it indented under that page."""
    key = pages[at][0]
    if "/" not in key or at == 0:
        return False
    before = pages[at - 1][0]
    return "/" not in before or before.rsplit("/", 1)[0] == key.rsplit("/", 1)[0]


def plain_text(markup):
    """The words of a piece of HTML, for the search and the pages' descriptions."""
    return html.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", markup))).strip()


def doc_sections(page, title, body):
    """The search index's entries for a page: one for each heading, with the words under
    it (code samples left out: they would swamp the words)."""
    body = re.sub(r"<pre\b.*?</pre>", " ", body, flags=re.S)
    entries = []
    pieces = re.split(r'(<h[1-3] id="[^"]*">.*?</h[1-3]>)', body)
    heading, anchor = title, ""
    for piece in pieces:
        found = re.match(r'<h([1-3]) id="([^"]*)">(.*?)</h[1-3]>', piece)
        if found:
            heading, anchor = plain_text(found.group(3)), "" if found.group(1) == "1" else found.group(2)
            continue
        words = plain_text(piece)
        if words or anchor:
            # A long section is cut: the index is for finding the section, not for reading it.
            entries.append({"p": page, "h": heading, "a": anchor, "x": words[:600]})
    return entries


DOC_PAGE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="stylesheet" href="{root}docs.css">
</head>
<body class="{kind}" data-root="{root}">
<input type="checkbox" id="menu" hidden>
<header class="top">
  <label for="menu" class="menu-button" title="Pages" aria-label="Show the pages">&#9776;</label>
  <a class="brand" href="{docs}index.html">bevy-ps2 <span>book</span></a>
  <nav class="top-links"><a class="here" href="{docs}index.html">Guides</a><a href="{root}index.html">Examples</a></nav>
  <form class="search" role="search" action="javascript:void 0">
    <input type="search" id="search" placeholder="Search the book" autocomplete="off" spellcheck="false" aria-label="Search the book">
    <kbd class="search-key">/</kbd>
    <div id="results" hidden></div>
  </form>
</header>
<div class="layout">
<nav class="sidebar" aria-label="Pages of the book">
<p class="phone-only"><a href="{root}index.html">The examples, running &rarr;</a></p>
{sidebar}
</nav>
<label for="menu" class="scrim" aria-hidden="true"></label>
<main>
<article class="prose" id="text">
{crumb}{body}
</article>
{pager}
<footer class="page-foot">{source} &middot; bevy-ps2 {version}</footer>
</main>
{toc}
</div>
<script type="module" src="{root}docs.js"></script>
</body>
</html>
"""


def doc_toc(headings, inline):
    """The page's own headings (## and ###) as a list of links."""
    items = [f'<li class="level{level}"><a href="#{anchor}">{markup}</a></li>' for level, anchor, markup in headings if level in (2, 3)]
    if len(items) < 2:
        return ""
    if inline:
        return f'<details class="toc-inline"><summary>On this page</summary><ul>{"".join(items)}</ul></details>\n'
    return f'<aside class="toc" aria-label="On this page"><p>On this page</p><ul>{"".join(items)}</ul></aside>'


def doc_home(text, markdown, contents, titles, docs_prefix, root):
    """docs/README.md as the book's home page: its opening, the ways in as cards, each
    category's pages as cards, and the rest as it is."""
    parts = re.split(r"^## +(.*?)\s*$", text, flags=re.M)
    opening, sections = parts[0], list(zip(parts[1::2], parts[2::2]))
    categories = dict(contents)
    first = next((key for _, pages in contents for key, _, _ in pages if key != "README"), "README")
    out = ['<div class="hero">', markdown.render(opening),
           f'<p class="actions"><a class="button primary" href="{docs_prefix}{doc_file(first)}">Start reading &rarr;</a>'
           f'<a class="button" href="{root}index.html">Try the examples</a></p>', "</div>"]
    for heading, body in sections:
        anchor = markdown.anchor(heading)
        out.append(f'<h2 id="{anchor}">{markdown.inline(heading)}</h2>')
        if heading in categories:
            cards = []
            for at, (key, title, description) in enumerate(categories[heading]):
                if key == "README":
                    continue
                kind = "card chapter" if nested(categories[heading], at) else "card"
                cards.append(f'<a class="{kind}" href="{docs_prefix}{doc_file(key)}"><b>{markdown.inline(title or titles[key])}</b>'
                             f'<span>{markdown.inline(description)}</span></a>')
            out.append(f'<div class="cards">{"".join(cards)}</div>')
            body = "\n".join(line for line in body.split("\n") if not line.lstrip().startswith("|"))
            out.append(markdown.render(body))
        elif re.match(r"\s*[-*] ", body.strip()):
            out.append(f'<div class="ways">{markdown.render(body)}</div>')
        else:
            out.append(markdown.render(body))
    return "\n".join(out)


def make_docs(site, examples):
    """The book: every page of docs/ as a page of the site's docs/ folder, with its search
    index (docs/search.js) and the pictures and files the pages link to.
    Returns {page: title}."""
    sources = doc_sources()
    titles = {}
    for key, source in sources.items():
        first = re.search(r"^# +(.*)$", open(os.path.join(ROOT, source), encoding="utf-8").read(), re.M)
        titles[key] = first.group(1).replace("`", "").strip() if first else key
    contents, folders = doc_book(set(sources))
    # Every page with where it is: (category, key, short title, description, the trail of
    # links above it, the pages its "previous" and "next" walk through).
    top = [(category, key, title or titles[key], description) for category, pages in contents for key, title, description in pages]
    order = [(category, key, short, description, [], top) for category, key, short, description in top]
    for folder, inside in folders.items():
        name = next(short for _, key, short, _ in top if key == folder)
        walk = [(name, folder, name, "")] + [(group, key, title, description) for group, pages in inside for key, title, description in pages]
        for group, pages in inside:
            for key, title, description in pages:
                order.append((f"{name} › {group}", key, title, description, [(name, folder, ""), (group, folder, slug(group))], walk))
    out = os.path.join(site, "docs")
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    version = toml_value(os.path.join(ROOT, "Cargo.toml"), "workspace.package", "version")

    index = []
    for category, key, short, description, trail, walk in order:
        source = sources[key]
        root = "../" * (key.count("/") + 1)
        docs_prefix = root + "docs/"
        markdown = Markdown(site_link(os.path.dirname(source), examples, titles, root))
        text = open(os.path.join(ROOT, source), encoding="utf-8").read()
        if trail:
            # The page's own "Category:" line is for reading the file; here the trail above says it.
            text = re.sub(r"^Category: .*\n\n?", "", text, count=1, flags=re.M)
        headings = []
        home = key == "README"
        body = doc_home(text, markdown, contents, titles, docs_prefix, root) if home else markdown.page(text, headings)
        if home:
            headings = []

        chapter_class = ' class="chapter"'

        def entry(other, title, chapter=False):
            here = ' class="here" aria-current="page"' if other == key else ""
            return f'<li{chapter_class if chapter else ""}><a{here} href="{docs_prefix}{doc_file(other)}">{markdown.inline(title or titles[other])}</a></li>'

        # The sidebar: the guides by category first ("Start here" on top), then the
        # folders of short pages, each sub-category folded away unless the page is in it.
        sidebar = []
        for group, pages in contents:
            rows = [entry(other, title, nested(pages, at)) for at, (other, title, _) in enumerate(pages) if other not in folders]
            if rows:
                sidebar.append(f'<p class="group">{html.escape(group)}</p><ul>' + "".join(rows) + "</ul>")
        for folder, inside in folders.items():
            name = next(short for _, other, short, _ in top if other == folder)
            sidebar.append(f'<p class="group">{html.escape(name)}</p><ul class="folder">')
            sidebar.append(entry(folder, f"All {name.lower()}"))
            for group, pages in inside:
                opened = " open" if any(other == key for other, _, _ in pages) else ""
                sidebar.append(f'<li class="fold"><details{opened}><summary>{html.escape(group)} <span>{len(pages)}</span></summary><ul>')
                sidebar.extend(entry(other, title) for other, title, _ in pages)
                sidebar.append("</ul></details></li>")
            sidebar.append("</ul>")
        pager = []
        place = next(at for at, other in enumerate(walk) if other[1] == key)
        for step, label, kind in ((-1, "Previous", "prev"), (1, "Next", "next")):
            if 0 <= place + step < len(walk):
                other = walk[place + step]
                pager.append(f'<a class="{kind}" href="{docs_prefix}{doc_file(other[1])}"><span>{label}</span>{markdown.inline(other[2])}</a>')
        crumb = " › ".join(f'<a href="{docs_prefix}{doc_file(other)}{"#" + anchor if anchor else ""}">{html.escape(name)}</a>'
                           for name, other, anchor in trail) or html.escape(category)
        page_html = DOC_PAGE.format(
            title=html.escape(f"{titles[key]} · bevy-ps2" if not home else "The bevy-ps2 book"),
            description=html.escape(plain_text(markdown.inline(description)) if description else titles[key]),
            root=root, docs=docs_prefix, kind="docs home" if home else "docs",
            sidebar="\n".join(sidebar),
            crumb="" if home else f'<p class="crumb">{crumb}</p>\n',
            body=body.replace("</h1>", "</h1>\n" + doc_toc(headings, True), 1),
            pager=f'<nav class="pager">{"".join(pager)}</nav>' if pager else "",
            source=html.escape(source), version=html.escape(version),
            toc=doc_toc(headings, False))
        os.makedirs(os.path.dirname(os.path.join(out, doc_file(key))), exist_ok=True)
        open(os.path.join(out, doc_file(key)), "w", encoding="utf-8").write(page_html)
        for found in doc_sections(doc_file(key), plain_text(markdown.inline(short)), body):
            found["t"] = plain_text(markdown.inline(short))
            found["c"] = category
            index.append(found)

    # A page that was folded into a chapter (tools/doc-moves.tsv: old page, where it went)
    # leaves a page at its old address that leads there, so that old links do not die.
    moves = os.path.join(ROOT, "tools", "doc-moves.tsv")
    for line in open(moves, encoding="utf-8").read().splitlines() if os.path.isfile(moves) else []:
        old, _, new = line.partition("\t")
        if not old.startswith("docs/") or old[5:-3] in sources:
            continue
        file, _, anchor = new.partition("#")
        there = os.path.relpath(os.path.join(out, doc_file(file[5:-3])), os.path.dirname(os.path.join(out, doc_file(old[5:-3]))))
        there = html.escape(there.replace(os.sep, "/") + ("#" + anchor if anchor else ""))
        os.makedirs(os.path.dirname(os.path.join(out, doc_file(old[5:-3]))), exist_ok=True)
        open(os.path.join(out, doc_file(old[5:-3])), "w", encoding="utf-8").write(
            f'<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8"><title>This page has moved · bevy-ps2</title>\n'
            f'<meta http-equiv="refresh" content="0; url={there}"><link rel="canonical" href="{there}"></head>\n'
            f'<body><p>This page is now part of a chapter: <a href="{there}">{html.escape(titles.get(file[5:-3], file))}</a>.</p></body></html>\n')
    # The search index, as a script and not as JSON: a script loads from a file: address too.
    with open(os.path.join(out, "search.js"), "w", encoding="utf-8") as f:
        f.write("// The book's search index, written by tools/gallery.py: one entry per heading.\n")
        f.write(f"window.bookIndex = {json.dumps(index, ensure_ascii=False, separators=(',', ':'))};\n")
    # Pictures and other files the guides link to (docs/images/, docs/first-game/).
    folder = os.path.join(ROOT, "docs")
    for relative in files_under(folder):
        if "/" in relative and not relative.endswith(".md"):
            os.makedirs(os.path.dirname(os.path.join(out, relative)), exist_ok=True)
            shutil.copy2(os.path.join(folder, relative), os.path.join(out, relative))
    json.dump({key: {"title": titles[key], "url": doc_file(key)} for key in titles}, open(os.path.join(out, "pages.json"), "w"), indent=1)
    return titles


def make_docs_only(site):
    """`--docs`: the book alone, with its styles, without building anything."""
    started = time.time()
    os.makedirs(site, exist_ok=True)
    for page in DOC_STYLES + ["web/gallery/highlight.js", "web/gallery/doc.html"]:
        shutil.copy2(os.path.join(ROOT, page), os.path.join(site, os.path.basename(page)))
    everything = {name for name in os.listdir(os.path.join(ROOT, "examples")) if os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml"))}
    titles = make_docs(site, everything)
    where = os.path.join(site, "docs")
    say(f"{len(titles)} pages of the book in {os.path.relpath(where, ROOT) if where.startswith(ROOT) else where}/; {time.time() - started:.1f} s")


def folder_size(folder):
    return sum(os.path.getsize(os.path.join(root, name)) for root, _, names in os.walk(folder) for name in names)


def generate(site, names, build=True):
    """Builds the site. Returns (the gallery's list, the examples that failed to build)."""
    started = time.time()
    everything = sorted(name for name in os.listdir(os.path.join(ROOT, "examples")) if os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")))
    unknown = [name for name in names if name not in everything]
    if unknown:
        sys.exit(f"gallery: no such example: {' '.join(unknown)}")
    chosen = names or everything
    skipped = {name: reason for name, reason in skipped_on_web().items() if name not in RUNS_ANYWAY}
    logs = os.path.join(ROOT, "target", "gallery-logs")
    os.makedirs(logs, exist_ok=True)
    os.makedirs(site, exist_ok=True)

    failures = {}
    to_build = [name for name in chosen if name not in skipped]
    for number, name in enumerate(to_build, 1):
        say(f"[{number}/{len(to_build)}] {name}" + ("" if build else " (not built: --no-build)"))
        failure = build_example(name, site, build, logs)
        if failure:
            failures[name] = failure
            say(f"  {name}: {failure[:200]}")
    viewer = build_viewer(site, build, logs)
    if not viewer:
        say("the model viewer (tools/viewer) did not build: models will not be shown in 3D (target/gallery-logs/viewer.log)")

    for page in PAGES:
        shutil.copy2(os.path.join(ROOT, page), os.path.join(site, os.path.basename(page)))
    docs = make_docs(site, set(everything))
    readme = open(os.path.join(ROOT, "README.md"), encoding="utf-8").read()

    # The list keeps the lines of examples that were not asked for this time.
    listing = os.path.join(site, "gallery.json")
    before = {entry["name"]: entry for entry in json.load(open(listing))["examples"]} if os.path.isfile(listing) else {}
    for name in chosen:
        before[name] = make_example(name, site, skipped.get(name), failures.get(name), docs, readme, set(everything))
    examples = [before[name] for name in everything if name in before]
    version = toml_value(os.path.join(ROOT, "Cargo.toml"), "workspace.package", "version")
    json.dump({"version": version, "viewer": viewer, "examples": examples}, open(listing, "w"), indent=1)

    failed = [name for name in chosen if name in failures and build]
    running = sum(1 for entry in examples if entry["runs"])
    say(f"{len(examples)} examples in {os.path.relpath(site, ROOT)}/: {running} run on the page, {len(examples) - running} are shown with their code only; "
        f"{folder_size(site) / 1048576:.0f} MB; {time.time() - started:.0f} s")
    for name in chosen:
        if name in skipped:
            say(f"  not built  {name}: {skipped[name]}")
    for name in failed:
        say(f"  FAILED     {name}: see target/gallery-logs/{name}.log")
    if not failed and build:
        say("every example that was built, built")
    return examples, failed


def serve(site, port, first=""):
    import functools, http.server

    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=site)
    handler.extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm", ".mjs": "text/javascript", ".js": "text/javascript"}
    handler.log_message = lambda *args: None
    with http.server.ThreadingHTTPServer(("127.0.0.1", port), handler) as server:
        say(f"open http://localhost:{port}/{first}   (Ctrl-C to stop)")
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


# --- The self-test ----------------------------------------------------------------------
def self_test(build=True):
    """Builds the site for one 2D example and one with models, and checks what came out."""
    site = os.path.join(ROOT, "target", "gallery-test")
    shutil.rmtree(site, ignore_errors=True)
    names = ["quads", "scene"]
    examples, failed = generate(site, names, build)
    passed, problems = 0, []

    def check(what, ok):
        nonlocal passed
        print(f"  {'ok  ' if ok else 'FAIL'}  {what}", flush=True)
        if ok:
            passed += 1
        else:
            problems.append(what)

    exists = lambda *parts: os.path.isfile(os.path.join(site, *parts))
    check("both examples built", not failed and [e["name"] for e in examples] == names and all(e["runs"] for e in examples))
    check("the site has its pages and the loader", all(exists(os.path.basename(page)) for page in PAGES))
    check("the site has the model viewer", exists("viewer", "viewer.wasm"))
    check("the guides are in the site", exists("docs", "models.html") and exists("docs", "index.html") and exists("docs", "search.js"))
    check_book(site, check)
    check("nothing in the pages asks another site for anything",
          not any(re.search(r"""(src|href)\s*=\s*["'](https?:)?//|@import|url\(\s*["']?https?:""", open(os.path.join(site, os.path.basename(page)), encoding="utf-8").read()) for page in PAGES))

    info = {name: json.load(open(os.path.join(site, "examples", name, "info.json"))) if exists("examples", name, "info.json") else {"files": []} for name in names}
    by_path = {name: {(e["group"], e["path"]): e for e in info[name]["files"]} for name in names}
    check("quads lists its sources", all(("source", path) in by_path["quads"] for path in ("src/lib.rs", "src/main.rs", "Cargo.toml")))
    check("scene lists its sources, its Blender file and what Blender exported",
          all(("source", path) in by_path["scene"] for path in ("src/lib.rs", "Cargo.toml", "art/Hamlet.blend", "assets/levels/LVL_Hamlet.glb")))
    check("scene lists the files the game loads",
          all(("built", path) in by_path["scene"] for path in ("levels/LVL_Hamlet.scn", "levels/LVL_Hamlet.0.qoi", "characters/CH_Walker.scn")))
    check("every file a page is given an address for is in the site",
          all(exists("examples", name, e["url"]) for name in names for e in info[name]["files"] if "url" in e))
    check("each example has its description, tags and header",
          all(info[name].get("description") and info[name].get("tags") and "<p>" in info[name].get("header", "") for name in names)
          and "2D" in info["quads"].get("tags", []) and "3D" in info["scene"].get("tags", []))

    level = by_path["scene"].get(("built", "levels/LVL_Hamlet.scn"), {}).get("figures", {})
    walker = by_path["scene"].get(("source", "assets/characters/CH_Walker.glb"), {})
    check("the level's figures are worked out", level.get("triangles", 0) > 50 and level.get("objects") == 17 and len(level.get("textures", [])) == 2 and level.get("texture_vram_kb", 0) > 0 and level.get("cameras") == 1)
    check("a .glb is shown as the scene made of it, with its animations",
          walker.get("kind") == "model" and walker.get("scene") == "characters/CH_Walker.scn" and [a["name"] for a in walker.get("figures", {}).get("animations", [])] == ["Idle", "Walk"])
    texture = by_path["scene"].get(("built", "levels/LVL_Hamlet.0.qoi"), {})
    preview = os.path.join(site, "examples", "scene", texture.get("picture", "missing"))
    if os.path.isfile(preview):
        width, height, channels, rows = png_rows(open(preview, "rb").read())
        _, _, rgba = qoi_pixels(open(os.path.join(site, "examples", "scene", "run", "levels", "LVL_Hamlet.0.qoi"), "rb").read())
        check("a texture's preview is the picture in the .qoi file, pixel for pixel", channels == 4 and b"".join(rows) == rgba and (width, height) == (texture["width"], texture["height"]))
    else:
        check("a texture's preview is the picture in the .qoi file, pixel for pixel", False)

    for name in names:
        picture = os.path.join(site, "examples", name, "thumb.png")
        if os.path.isfile(picture):
            width, height, _, rows = png_rows(open(picture, "rb").read())
            check(f"{name}'s thumbnail is a picture, not one colour", width == 640 and height in (448, 512) and len(set(rows)) > 8)
        else:
            check(f"{name}'s thumbnail is a picture, not one colour", False)

    # The game, loaded with the module the page uses (web/ps2.js), from the site's files.
    scratch = os.path.join(site, "self-test")
    os.makedirs(scratch, exist_ok=True)
    for name in names:
        shot = shoot(os.path.join(site, "examples", name, "run", f"{name}.wasm"), os.path.join(scratch, f"{name}.png"), "--result")
        check(f"{name} reaches PS2TEST status=0 from the site's files", bool(shot) and shot["status"] == 0)

    # The viewer: the level from two sides, and a character whose animation plays.
    def view(scene, picture, *options):
        figures = by_path["scene"].get(("built", scene), {}).get("figures", {})
        folder = os.path.join(scratch, "viewer")
        if not os.path.isdir(folder):
            shutil.copytree(os.path.join(site, "examples", "scene", "run"), folder)
            if exists("viewer", "viewer.wasm"):
                shutil.copy2(os.path.join(site, "viewer", "viewer.wasm"), os.path.join(folder, "scene.wasm"))
        return shoot(os.path.join(folder, "scene.wasm"), os.path.join(scratch, picture), "--frames=20", f"--file=viewer.txt={scene}\n{figures.get('view', '')}\n", *options)

    front = view("levels/LVL_Hamlet.scn", "level-front.png")
    # The left stick held over, which is how the page sends a drag of the mouse.
    side = view("levels/LVL_Hamlet.scn", "level-side.png", "--pad=1:0:127:0:0:0")
    check("the viewer shows the level", bool(front) and front["error"] is None and front["colours"] > 50)
    same = front and side and open(os.path.join(scratch, "level-front.png"), "rb").read() == open(os.path.join(scratch, "level-side.png"), "rb").read()
    check("dragging turns the camera: the picture changes", bool(side) and side["colours"] > 50 and not same)
    walker_shot = view("characters/CH_Walker.scn", "walker.png")
    check("the viewer plays a character's first animation", bool(walker_shot) and any("animation 1 of 2: Idle" in line for line in walker_shot["printed"]) and walker_shot["colours"] > 4)
    missing = view("levels/LVL_Nowhere.scn", "missing.png")
    check("a scene that is not there is an error the page can show", bool(missing) and "could not load" in (missing["error"] or ""))

    # The highlighter must not lose or change a character, and the pages' scripts must parse.
    sources = [os.path.join(site, "examples", name, e["url"]) for name in names for e in info[name]["files"] if e.get("kind") == "code"]
    sources += [os.path.join(ROOT, "tools", "gallery.py"), os.path.join(ROOT, "web", "player.js"), os.path.join(ROOT, "Cargo.toml")]
    code, output = run(["node", "tools/gallery-check.mjs", *sources])
    print("\n".join("        " + line for line in output.strip().split("\n")[-4:]))
    check(f"the highlighter gives back every character of {len(sources)} files", code == 0)
    for script in ("example.js", "highlight.js", "docs.js", "player.js", "ps2.js", "docs/search.js"):
        code, _ = run(["node", "--check", os.path.join(site, script)])
        check(f"{script} parses", code == 0)

    # Markdown: the pieces the docs use.
    markdown = Markdown(site_link("docs", {"quads"}, {"models": "Models"}, "../"))
    made = markdown.page("# A *title*\n\nText with `code`, a [guide](models.md#lod), [an example](../examples/quads/src/lib.rs), `examples/quads` and <b>bold</b> & more.\n\n- one\n- two\n  ```rust\n  let a = 1 < 2;\n  ```\n\n| a | b |\n|---|---|\n| 1 | `2` |\n\n## Same\n\n## Same\n")
    check("Markdown: headings, links into the site, lists, code and tables",
          all(piece in made for piece in ('<h1 id="a-title">A <em>title</em></h1>', '<a href="../docs/models.html#lod">guide</a>',
                                          '<a href="../example.html?example=quads&amp;file=src/lib.rs">an example</a>', "<b>bold</b> &amp; more",
                                          '<a href="../example.html?example=quads"><code>examples/quads</code></a>', 'id="same"', 'id="same-1"',
                                          "<ul>", 'data-language="rust">let a = 1 &lt; 2;</pre>', "<td><code>2</code></td>")))

    print(f"gallery self-test: {passed} passed, {len(problems)} failed")
    return 0 if not problems else 1


def load_doc_page():
    """tools/doc-page.py as a module: it knows where every example's section is."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("doc_page", os.path.join(ROOT, "tools", "doc-page.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check_book(site, check):
    """The checks of the book's pages (the self-test's, and `--docs --self-test`'s)."""
    folder = os.path.join(site, "docs")
    pages = [os.path.join(root, name) for root, _, names in os.walk(folder) for name in names if name.endswith(".html")]
    texts = {page: open(page, encoding="utf-8").read() for page in pages}
    sources = doc_sources()
    contents, folders = doc_book(set(sources))
    check(f"every page of the book is in the site ({len(sources)})", all(os.path.isfile(os.path.join(folder, doc_file(key))) for key in sources))
    check("the contents (docs/README.md) have their categories, and every page is in one",
          contents[0][0] == "Start here" and "How Bevy runs on a PS2" in [group for group, _ in contents] and contents[-1][0] != "More pages")
    home = texts.get(os.path.join(folder, "index.html"), "")
    listed = sum(len(pages) for _, pages in contents)
    check("the home page has the ways in, the listed pages as cards, and a way to the examples",
          'class="ways"' in home and home.count('class="card') >= listed - 1 and 'href="../index.html"' in home)
    # The examples' folder: its index, and under it the pages of the small games.
    inside = {index: [key for _, pages in groups for key, _, _ in pages] for index, groups in folders.items()}
    check(f"the examples' index nests the pages of the small games ({', '.join(f'{index[:-7]} {len(groups)}/{len(inside[index])}' for index, groups in folders.items())})",
          set(folders) == {"examples/README"} and len(inside["examples/README"]) >= 8)
    examples = {name for name in os.listdir(os.path.join(ROOT, "examples")) if os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml"))}
    doc_page = load_doc_page()
    placed = doc_page.places("examples")
    ids_of = lambda path: set(re.findall(r'\bid="([^"]+)"', texts.get(os.path.join(folder, doc_file(path[5:-3])), "")))
    lost = sorted(name for name in examples if name not in placed or (placed[name].level > 1 and placed[name].anchor not in ids_of(placed[name].path))
                  or not ids_of(placed[name].path))
    check(f"every example has its section in a chapter, or a page of its own ({len(examples)}; {len(lost)} do not{': ' + ', '.join(lost[:5]) if lost else ''})", not lost)
    moves = [line.split("\t") for line in open(os.path.join(ROOT, "tools", "doc-moves.tsv"), encoding="utf-8").read().splitlines() if line.strip()]
    stubs = [old for old, _ in moves if 'http-equiv="refresh"' not in texts.get(os.path.join(folder, doc_file(old[5:-3])), "")]
    check(f"every page that was folded into a chapter leaves a page that leads to where it went ({len(moves)}; {len(stubs)} do not)", moves and not stubs)
    wrong = []
    for index, keys in inside.items():
        for at, key in enumerate(keys):
            text = texts.get(os.path.join(folder, doc_file(key)), "")
            crumb = re.search(r'<p class="crumb">(.*?)</p>', text)
            before = doc_file(keys[at - 1] if at else index).split("/")[-1]
            ok = (crumb and crumb.group(1).count("<a ") == 2 and f'{doc_file(index).split("/")[-1]}#' in crumb.group(1)
                  and text.count("<details open>") == 1 and re.search(r'<details open>.*?aria-current="page"', text, re.S)
                  and re.search(rf'class="prev" href="[^"]*/{re.escape(before)}"', text)
                  and (at + 1 == len(keys) or re.search(rf'class="next" href="[^"]*/{re.escape(doc_file(keys[at + 1]).split("/")[-1])}"', text))
                  and "Category: " not in text)
            if not ok:
                wrong.append(key)
    check(f"a short page has its trail (folder › sub-category), its sub-category open in the sidebar, and previous and next inside its folder ({len(wrong)} do not{': ' + ', '.join(wrong[:5]) if wrong else ''})",
          not wrong)
    aim = texts.get(os.path.join(folder, "examples", "rally.html"), "")
    check("a short page's picture comes from the folder above it, and the index shows it small",
          'src="../../docs/images/examples/rally.png"' in aim and os.path.isfile(os.path.join(folder, "images", "examples", "aim.png"))
          and 'class="thumb" src="../../docs/images/examples/aim.png"' in texts.get(os.path.join(folder, "examples", "README.html"), ""))
    marked = [page for page, text in texts.items() if text.count('aria-current="page"') != 1 and 'http-equiv="refresh"' not in text]
    check("each page marks itself, once, in the sidebar", not marked)
    ids = {page: set(re.findall(r'\bid="([^"]+)"', text)) for page, text in texts.items()}
    dead = []
    for page, text in texts.items():
        for target in re.findall(r'(?:href|src)="([^"]+)"', text):
            target = html.unescape(target)
            if re.match(r"(https?:|mailto:|javascript:)", target):
                continue
            path, _, anchor = target.partition("#")
            path = path.split("?")[0]
            whole = os.path.normpath(os.path.join(os.path.dirname(page), path)) if path else page
            if not whole.startswith(folder + os.sep) and os.path.basename(whole) in ("index.html", "example.html", "docs.css", "docs.js"):
                continue
            if not os.path.exists(whole) or (anchor and whole in ids and anchor not in ids[whole]):
                dead.append(f"{os.path.relpath(page, site)}: {target}")
    check(f"every link and picture of the book's pages leads somewhere ({len(dead)} do not{': ' + ', '.join(dead[:5]) if dead else ''})", not dead)
    check("nothing in the book's pages asks another site for anything",
          not any(re.search(r"""src\s*=\s*["'](https?:)?//|<link[^>]+href\s*=\s*["'](https?:)?//|@import|url\(\s*["']?https?:""", text) for text in texts.values()))
    index = open(os.path.join(folder, "search.js"), encoding="utf-8").read() if os.path.isfile(os.path.join(folder, "search.js")) else ""
    entries = json.loads(index[index.index("=") + 1:].strip().rstrip(";")) if "=" in index else []
    check(f"the search index has every page's headings ({len(entries)} entries, {len(index) // 1024} KB)",
          {entry["p"] for entry in entries} >= {doc_file(key) for key in sources} and any(entry["h"] == "What you need" for entry in entries)
          and any(entry["p"] == "examples/rally.html" and "›" in entry["c"] for entry in entries)
          and any(entry["h"] == "The mist example" for entry in entries))


def main():
    arguments = sys.argv[1:]
    if "-h" in arguments or "--help" in arguments:
        sys.exit(__doc__)
    options = {a for a in arguments if a.startswith("--")}
    names = [a.rstrip("/").split("/")[-1] for a in arguments if not a.startswith("--")]
    port, site = 8000, os.path.join(ROOT, "target", "gallery")
    for option in sorted(options):
        if option.startswith("--port="):
            port = int(option.split("=")[1])
        elif option.startswith("--out="):
            site = os.path.abspath(option.split("=", 1)[1])
        elif option not in ("--run", "--no-build", "--self-test", "--docs"):
            sys.exit(f"gallery: unknown option {option}\n\n{__doc__}")
    build = "--no-build" not in options
    if "--self-test" in options and "--docs" in options:
        site = os.path.join(ROOT, "target", "gallery-test")
        make_docs_only(site)
        problems = []
        check_book(site, lambda what, ok: (print(f"  {'ok  ' if ok else 'FAIL'}  {what}", flush=True), ok or problems.append(what)))
        print(f"book self-test: {len(problems)} failed")
        sys.exit(1 if problems else 0)
    if "--self-test" in options:
        sys.exit(self_test(build))
    if "--docs" in options:
        make_docs_only(site)
        if "--run" in options:
            serve(site, port, "docs/index.html")
        sys.exit(0)
    _, failed = generate(site, names, build)
    if "--run" in options:
        serve(site, port)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
