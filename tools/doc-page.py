#!/usr/bin/env python3
"""Starts the section of an example, a Blender property or a feature in a chapter of the
book, and keeps what is written from the examples' code in step.

    tools/doc-page.py example <name> --chapter=docs/effects.md
    tools/doc-page.py example <name> --page            (a whole small game: docs/examples/<name>.md)
    tools/doc-page.py property <Name> --chapter=docs/effects.md
    tools/doc-page.py feature "Fog by distance" --chapter=docs/effects.md
    tools/doc-page.py index [--check] [--only=docs/effects.md]
    tools/doc-page.py quotes [--only=docs/effects.md]

The book is chapters by topic (docs/<topic>.md). A chapter explains its topic whole; in
it, three kinds of section are known by their headings and checked by tools/check-docs.py:

    The `<name>` example      one for every folder of examples/, in one chapter (or a page
                              of its own, docs/examples/<name>.md, for a whole small game)
    The `<Name>` property     one for every Blender custom property the loader or the
                              converter reads (the names Blender must use have fixed
                              headings too: CONVENTIONS below)
    a feature                 any section with a sub-section "Used in" that is not a property's

`example`, `property` and `feature` write the section at the end of the chapter (or of
its group of such sections) with everything that can be read from the repository filled
in, and a line `TODO: ...` wherever a person must write. tools/check-docs.py fails while
a TODO is left. The sub-sections a section must have are in NEEDED below.

`index` writes what comes from looking through every example's code, asset scripts and
asset files:
- under every "Used in": the table of every example that uses the feature or property,
  with the file and line. The text begins with a sentence that names what is looked for
  ("Every example in which `Fog` or `NoFog` is found ..."): change the words in that
  sentence to change the search. A name alone is a whole word of Rust code; `.ray` is a
  method or field; `"SpawnPoint"` is that text in quotes, also in asset files;
  `file:assets/levels/LVL_*` is a file of the example. The table's third column, "What
  it does there", is yours to write and is kept, and so is what is written under the
  table (the experiments to try).
- under every example's "Uses": the table of every feature and property found in it,
  linked, with where in the example it is.
- the three tables at the end of the book (docs/examples/README.md, docs/features.md,
  docs/properties.md): a row whose section is gone is taken out, a section without a
  row gets one under "Not sorted yet" (move it to its category by hand), and an
  example's row is led to where its section is now.
`index --check` changes nothing and fails if anything would change: tools/check-docs.py
runs it. `--only=<page>[,<page>...]` writes those pages alone.

Code in the book is quoted from the examples, which are compiled and checked, never
made up. A quoted block has a line right above it that says where it is from:

    From `examples/mist/src/lib.rs`, lines 160-166:

(the line numbers may be left out). tools/check-docs.py fails when the block is no
longer in that file: every line of it must be a line of the file, in order; indentation
does not count, and lines may be left out where the block says `// ...`. When the file
has only moved the code, `quotes` writes the line numbers again.
"""
import os
import re
import sys
import textwrap

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The sub-sections of each kind of section, in order. tools/check-docs.py reads these.
SECTIONS = {
    "examples": ["What it shows", "Picture", "Run it", "Controls", "Its assets", "A tour of the source", "What it checks", "Ideas to change", "Uses",
                 "Console status", "Files", "See also"],
    "properties": ["What it does", "Where to put it in Blender", "Value and default", "What it becomes in the game", "Example",
                   "The same from code", "What the converter and the loader do", "Try changing", "Common mistakes", "Shown by",
                   "Used in", "Limits and messages"],
    "features": ["Try changing", "Common mistakes", "Used in"],
}
# What a section inside a chapter must have (an example with a page of its own has all
# of SECTIONS). Anything else of SECTIONS that it has must stand in that order; a chapter
# may put other sub-sections between them.
NEEDED = {
    "examples": ["Run it", "A tour of the source", "What it checks", "Ideas to change", "Uses"],
    "properties": ["Value and default", "The same from code", "What the converter and the loader do", "Try changing", "Used in"],
    "features": ["Try changing", "Used in"],
}
# Sub-sections a section may still lack: those written before the book asked for a walk
# through real code everywhere. One that is there must be in its place.
# (Empty once every chapter has been brought up; nothing new may be added here.)
OPTIONAL = {"examples": set(), "properties": set(), "features": set()}
# Code quoted from the repository: a line "From `path`:" or "From `path`, lines 10-24:"
# right above a code block. tools/check-docs.py checks that the block is still in the file.
QUOTE = re.compile(r"^From `([\w./-]+)`(?:, lines? (\d+)(?:-(\d+))?)?:[ \t]*\n\n?(```[^\n]*\n.*?^```)", re.M | re.S)
ELIDED = {"// ...", "...", "# ...", "// …", "…"}


def quotes(text):
    """The code a page quotes from files of the repository:
    [(path, first line or None, last line or None, the block's lines, where the "From" line is)]."""
    found = []
    for quote in QUOTE.finditer(text):
        lines = quote.group(4).split("\n")[1:-1]
        first = int(quote.group(2)) if quote.group(2) else None
        found.append((quote.group(1), first, int(quote.group(3) or first) if first else None, lines, quote.start()))
    return found


def locate(lines, source):
    """Where a quoted block is in a file's lines: (first, last), counted from 1, or None.
    Every line of the block that is not blank and not an elision (`// ...`) must be a
    line of the file, in the same order; spaces at either end do not count, so a block
    may be quoted with less indentation, and lines may be left out between two that are kept."""
    wanted = [line.strip() for line in lines if line.strip() and line.strip() not in ELIDED]
    if not wanted:
        return None
    stripped = [line.strip() for line in source]
    best = None
    for start in (at for at, line in enumerate(stripped) if line == wanted[0]):
        at, ok = start, True
        for line in wanted[1:]:
            try:
                at = stripped.index(line, at + 1)
            except ValueError:
                ok = False
                break
        if ok and (best is None or at - start < best[1] - best[0]):
            best = (start + 1, at + 1)
    return best


def check_quotes(path, fix=False):
    """What is wrong with the code a page quotes: a file that is gone, a block that is no
    longer in its file, line numbers that have moved. With `fix` the line numbers are
    written again from where the block is now."""
    text, wrong, moved = read(path), [], []
    for file, first, last, lines, where in quotes(text):
        if not os.path.isfile(os.path.join(ROOT, file)):
            wrong.append(f"{path}: quotes `{file}`, which is not there")
            continue
        found = locate(lines, read(file).split("\n"))
        if not found:
            wrong.append(f"{path}: the code quoted from `{file}` (\"{next(line.strip() for line in lines if line.strip())[:50]}\") is not in that file "
                         "any more: quote it again")
        elif first is not None and (first, last) != found:
            moved.append((where, file, found))
            if not fix:
                wrong.append(f"{path}: the code quoted from `{file}` is now at lines {found[0]}-{found[1]}, not {first}-{last}: "
                             "run tools/doc-page.py quotes")
    if fix and moved:
        for where, file, (first, last) in sorted(moved, reverse=True):
            end = text.index(":", where + len(file) + 7)
            text = text[:where] + f"From `{file}`, lines {first}-{last}" + text[end:]
        open(os.path.join(ROOT, path), "w", encoding="utf-8").write(text)
    return wrong


# What each folder's pages are called in its index, and the columns of the index's tables.
KINDS = {
    "examples": ("Examples", "| Example | What it shows | Run it | Picture |\n|---|---|---|---|"),
    "properties": ("Properties", "| Property or name | Value | On what | What it does | Shown by |\n|---|---|---|---|---|"),
    "features": ("Features", "| Feature | What it is | Example program |\n|---|---|---|"),
}
NO_EXAMPLE = {"features": "None yet.", "properties": "No example shows this yet."}


def read(*parts):
    return open(os.path.join(ROOT, *parts), encoding="utf-8").read()


def book_pages():
    """Every Markdown file under docs/, from the top of the repository."""
    return [os.path.relpath(os.path.join(root, name), ROOT) for root, _, names in os.walk(os.path.join(ROOT, "docs"))
            for name in names if name.endswith(".md")]


def title(text):
    found = re.search(r"^# +(.*?)\s*$", text, re.M)
    return found.group(1) if found else ""


def first_sentence(text):
    """The first sentence of a piece of Markdown: its first paragraph, up to the first full
    stop that ends a sentence. Pictures and code blocks are passed over."""
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    for paragraph in re.split(r"\n\s*\n", text.strip()):
        paragraph = " ".join(line.strip() for line in paragraph.split("\n"))
        if not paragraph or paragraph.startswith(("![", "|", "#", ">")):
            continue
        paragraph = re.sub(r"^[-*] +", "", paragraph)
        # A full stop inside `code` or a link's address does not end a sentence.
        masked = re.sub(r"`[^`]*`|\]\([^)]*\)", lambda m: "x" * len(m.group(0)), paragraph)
        end = re.search(r"[.!?:](?=\s+[A-Z`\[*(]|\s*$)", masked)
        sentence = paragraph[:end.end()] if end else paragraph
        return sentence.rstrip(".:").replace("|", "\\|")
    return ""


# --- What can be read from an example's folder ---------------------------------------------
def example_sources(name):
    """An example's Rust files; the two physics trials' game is crates/physics-trial."""
    folders = [os.path.join("examples", name, "src")]
    if name.startswith("trial-"):
        folders.append(os.path.join("crates", "physics-trial", "src"))
    found = []
    for folder in folders:
        for root, _, names in os.walk(os.path.join(ROOT, folder)):
            found.extend(os.path.relpath(os.path.join(root, file), ROOT) for file in sorted(names) if file.endswith(".rs"))
    return found


def header(name):
    """The comment at the top of an example's src/lib.rs (or main.rs), without its `//!`."""
    for file in ("lib.rs", "main.rs"):
        path = os.path.join(ROOT, "examples", name, "src", file)
        if os.path.isfile(path):
            lines = []
            for line in open(path, encoding="utf-8"):
                if not line.startswith("//!"):
                    if lines:
                        break
                    continue
                lines.append(line[3:].strip("\n")[1:] if line[3:4] == " " else line[3:].strip("\n"))
            if lines:
                return "\n".join(lines)
    return ""


def description(name):
    found = re.search(r'^description\s*=\s*"((?:[^"\\]|\\.)*)"', read("examples", name, "Cargo.toml"), re.M)
    return found.group(1).replace('\\"', '"') if found else ""


def string_literal(source, at):
    """The Rust string that starts at source[at] == '"': (its text, the place after it)."""
    out, at = [], at + 1
    while at < len(source) and source[at] != '"':
        if source[at] == "\\":
            follower = source[at + 1]
            if follower == "\n":
                at += 2
                while source[at] in " \t\n":
                    at += 1
                continue
            out.append({"n": " ", "t": " "}.get(follower, follower))
            at += 2
            continue
        out.append(source[at])
        at += 1
    return re.sub(r"\s+", " ", "".join(out)), at + 1


def checks(name):
    """The checks an example's source makes: the name given to each `.check(` call, in the
    order they are written. A name put together while the program runs (`format!`) is
    given with its `{}` places; one that is not written at the call at all, as the code."""
    found = []
    for path in example_sources(name):
        source = re.sub(r"^\s*//.*$", "", read(path), flags=re.M)
        for call in re.finditer(r"\.check\(\s*", source):
            at = call.end()
            made = re.match(r"&?\s*format!\(\s*", source[at:])
            if made:
                at += made.end()
            if source[at] == '"':
                found.append(string_literal(source, at)[0])
            else:
                found.append("`" + re.split(r",\s*\n|,\s", source[at:at + 80])[0].strip() + "` (a name worked out as it runs)")
    return found


def engine_types(name):
    """The names an example takes from `bevy_ps2` that have an entry in docs/reference.md."""
    described = set(re.findall(r"^###+ `(\w+)`", read("docs", "reference.md"), re.M))
    used = set()
    for path in example_sources(name):
        source = read(path)
        for block in re.findall(r"\buse bevy_ps2::\{(.*?)\};", source, re.S):
            used.update(re.findall(r"\b[A-Z]\w+", block))
        used.update(re.findall(r"\bbevy_ps2::(?:\w+::)*([A-Z]\w+)", source))
    return sorted(used & described)


def crates_used(name):
    block = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", read("examples", name, "Cargo.toml"), re.M | re.S)
    return re.findall(r"^([\w-]+)", block.group(1) if block else "", re.M)


def files_of(name):
    """An example's files, as the lines of its page's "Files": its sources, its assets by
    folder, the scripts that make them and its Blender files."""
    folder = os.path.join(ROOT, "examples", name)
    lines = []
    sources = sorted(file for file in os.listdir(os.path.join(folder, "src")) if file != "main.rs")
    lines.append(f"- `examples/{name}/src/{sources[0]}`" + (f", with {', '.join(f'`{file}`' for file in sources[1:])} beside it" if sources[1:] else "")
                 + ": the program")
    for script in sorted(file for file in os.listdir(folder) if re.fullmatch(r"make[-_][\w-]+\.py", file)):
        lines.append(f"- `examples/{name}/{script}`: the script that makes its assets (run it again to change them)")
    art = os.path.join(folder, "art")
    if os.path.isdir(art):
        blends = sorted(file for file in os.listdir(art) if file.endswith(".blend"))
        lines.append(f"- `examples/{name}/art/`: the Blender sources" + (f" ({', '.join(f'`{file}`' for file in blends)})" if blends else ""))
    assets = os.path.join(folder, "assets")
    if os.path.isdir(assets):
        held = []
        for root, _, names in sorted(os.walk(assets)):
            names = sorted(file for file in names if not file.startswith("."))
            if names:
                where = os.path.relpath(root, assets)
                shown = ", ".join(f"`{file}`" for file in names[:4]) + (f" and {len(names) - 4} more" if len(names) > 4 else "")
                held.append(f"`{where}/`: {shown}" if where != "." else shown)
        lines.append(f"- `examples/{name}/assets/`: what the game reads by name; " + "; ".join(held))
    return lines


def properties_read():
    """Every custom property the loader or the converter reads by name (tools/check-docs.py
    has the same list and checks that each has a page)."""
    loader = read("crates", "bevy_ps2", "src", "scene.rs").split("\nmod tests")[0]
    found = set(re.findall(r'(?:\.has|\.number|\.text|\bnumber|\bbits)\("([A-Z]\w*)"', loader))
    found.update(re.findall(r'\b(?:name|n|key) == "([A-Z]\w*)"', loader))
    found.update(re.findall(r'\("([A-Z]\w*)", Value::', loader))
    converter = read("tools", "gltf2scene.py")
    found.update(re.findall(r'extras\.get\("(\w+)"\)', converter))
    found.update(name.rstrip(".") for name in re.findall(r'startswith\("(Event\.)"\)', converter))
    defaults = re.search(r"^DEFAULTS = \{(.*?)^\}", read("tools", "lod.py"), re.M | re.S)
    found.update(re.findall(r'^    "(\w+)":', defaults.group(1) if defaults else "", re.M))
    # So is every property an engine component reads when it is made from one (an
    # `impl FromProperty`: the property's own value, and the others it looks at beside it).
    # (Written `impl FromProperty`, `impl crate::FromProperty` or with a type parameter;
    # `impl FromScene` is the same for a rule that waits for the object's whole scene.
    # The property's own name is in the sentence above the impl, as the line a game
    # writes: `app.property::<T>("Name")`.)
    lists = r'^(?:pub\(crate\) )?const \w+: \[&str; \d+\] = \[(.*?)\];'
    for path in sorted(os.listdir(os.path.join(ROOT, "crates", "bevy_ps2", "src"))):
        source = read("crates", "bevy_ps2", "src", path).split("\nmod tests")[0] if path.endswith(".rs") else ""
        for above, body in re.findall(r"((?:^///[^\n]*\n)*)^impl(?:<[^>\n]*>)? (?:crate::)?From(?:Property|Scene) for [\w<>]+ \{\n(.*?)^\}",
                                      source, re.M | re.S):
            found.update(re.findall(r'"([A-Z]\w*)"', body))
            found.update(re.findall(r'app\.property(?:_in_scene)?::<[^(\n]*>\("([A-Z]\w*)"\)', above))
        found.update(re.findall(r'"([A-Z]\w*)"', " ".join(re.findall(lists, source, re.M | re.S))))
    return found


def where_named(word, folders=("examples",), endings=(".rs", ".py")):
    """The examples whose sources or asset scripts name a word."""
    found = []
    for name in sorted(os.listdir(os.path.join(ROOT, "examples"))):
        for root, _, names in os.walk(os.path.join(ROOT, "examples", name)):
            if any(file.endswith(endings) and re.search(rf'"{re.escape(word)}\b', open(os.path.join(root, file), encoding="utf-8", errors="replace").read())
                   for file in names):
                found.append(name)
                break
    return found


def wrapped(text):
    """A page's long lines folded at 90 characters, as the book's pages are written. Tables,
    headings, pictures, code and the two lines `index` rewrites are left whole."""
    out, fenced = [], False
    for line in text.split("\n"):
        if line.startswith("```"):
            fenced = not fenced
        if fenced or len(line) <= 92 or line.startswith(("|", "#", "![")):
            out.append(line)
        else:
            out.extend(textwrap.wrap(line, 90, subsequent_indent="  " if line.startswith("- ") else "", break_long_words=False, break_on_hyphens=False))
    return "\n".join(out)


# --- The pages ------------------------------------------------------------------------------
# --- Where things are used: every example's code and assets, looked through --------------------
# A feature's or a property's page has a section "Used in" that begins with one sentence:
#
#     Every example in which `Fog` or `NoFog` is found (...):
#
# The words in `backticks` before "is found" are what is looked for, and the table under
# the sentence is written from what is found. A word is looked for by its shape:
#     `Fog`              the name `Fog` as a whole word in an example's Rust code (comments left out)
#     `.ray`             that method or field of a value: `.ray(`, `.unlit = true`
#     `"SpawnPoint"`     that text in quotes: in Rust, in the scripts that make assets, in
#                        the asset files (.glb, .gltf) and as a key of a .toml file;
#                        `"Event.` (no closing quote) is anything that begins so
#     `file:assets/levels/LVL_*`   files of the example with such a path
USED_IN = re.compile(r"^(Every example in which )((?:(?!\n\n).)*?)(\s+is\s+found\b(?:(?!\n\n).)*)\n", re.M | re.S)
NOT_USED = "Nothing to look for in the examples' code: this is a tool or an option of the build, not\nsomething a program names.\n"
USED_IN_NOTE = ("(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset files; "
                "the words looked for are the ones in this sentence)")
_files = {}


def example_names():
    return sorted(name for name in os.listdir(os.path.join(ROOT, "examples")) if os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")))


def example_files(name):
    """An example's files: [(path from the example's folder, its text or bytes)]. Rust has
    its comments blanked, so that a name in a comment is not a use; line numbers stay."""
    if name not in _files:
        found, folder = [], os.path.join(ROOT, "examples", name)
        for root, folders, names in os.walk(folder):
            folders[:] = sorted(f for f in folders if f != "art")
            for file in sorted(name for name in names if not name.startswith(".")):   # (.DS_Store)
                path = os.path.join(root, file)
                relative = os.path.relpath(path, folder).replace(os.sep, "/")
                if file.endswith(".rs"):
                    text = open(path, encoding="utf-8").read()
                    found.append((relative, re.sub(r"//[^\n]*", "", text)))
                elif file.endswith((".py", ".toml")) and file != "Cargo.toml":
                    found.append((relative, open(path, encoding="utf-8").read()))
                elif file.endswith((".glb", ".gltf")):
                    found.append((relative, open(path, "rb").read()))
                else:
                    found.append((relative, None))
        _files[name] = found
    return _files[name]


def find_word(word, name):
    """Where a word (see above) is first found in an example: (file, line or None), or None."""
    files = example_files(name)
    if word.startswith("file:"):
        pattern = re.compile(re.escape(word[5:]).replace(r"\*", "[^/]*") + r"$" if "*" in word else re.escape(word[5:]))
        return next(((file, None) for file, _ in files if pattern.search(file)), None)
    if word.startswith('"'):
        inside = word.strip('"')
        literal = '"' + inside + ('"' if word.endswith('"') and len(word) > 1 else "")
        for file, content in files:
            if isinstance(content, bytes):
                if literal.encode() in content:
                    return file, None
            elif content is not None:
                for number, line in enumerate(content.split("\n"), 1):
                    if literal in line or (file.endswith(".toml") and re.match(rf"\s*{re.escape(inside)}\s*=", line)):
                        return file, number
        return None
    pattern = re.compile(rf"\.{re.escape(word[1:])}(?![\w])" if word.startswith(".") else rf"(?<![\w]){re.escape(word)}" + (r"(?![\w])" if re.match(r"\w", word[-1]) else ""))
    for file, content in files:
        if file.endswith(".rs") and content:
            for number, line in enumerate(content.split("\n"), 1):
                # A `use` line only brings the name in; the use is further down.
                if pattern.search(line) and not re.match(r"\s*(pub )?use\b", line) and not _in_use_block(content, number):
                    return file, number
    return None


def _in_use_block(content, number):
    """Whether a line of Rust is inside a `use a::{ ... };` that runs over several lines."""
    lines = content.split("\n")
    for at in range(number - 1, max(number - 40, -1), -1):
        line = lines[at]
        if re.match(r"\s*(pub )?use\b", line):
            return ";" not in "".join(lines[at:number - 1])
        if ";" in line and at != number - 1:
            return False
    return False


# --- The book as parts: every heading with what is under it -----------------------------------
# The titles of the sections of the names Blender must use (the other properties' sections
# are titled "The `Name` property").
CONVENTIONS = {
    "LVL": "`LVL_<Name>` collections", "COL": "`COL_<Name>` collections", "PROP": "`PROP_<Name>` collections",
    "CH": "`CH_<Name>` collections", "DEV": "`DEV_<Name>` collections",
    "LOD-names": "`<name>_LOD1`, `_LOD2`, `_LOD3` object names",
    "marker-names": "Marker names: `<name>`, `<name>.001`, `<name>.002`",
    "animation-names": "Animation names: the names of NLA tracks", "bone-names": "Bone names",
    "full-png": "`<picture>.full.png` file names", "your-own": "Your own properties",
}
INDEXES = {"examples": "docs/examples/README.md", "properties": "docs/properties.md", "features": "docs/features.md"}
UNSORTED = "Not sorted yet"


class Part:
    """A heading of a page with what is under it. `body` is where its own text begins,
    `next` where the next heading of any level is, `end` where the next heading of its
    level or above is (so text[start:end] is the section with its sub-sections)."""

    def __init__(self, path, level, title, anchor, start, body):
        self.path, self.level, self.title, self.anchor, self.start, self.body = path, level, title, anchor, start, body
        self.next = self.end = None
        self.parent = None

    def link(self, origin):
        """The link to this part from a page."""
        file = os.path.relpath(os.path.join(ROOT, self.path), os.path.dirname(os.path.join(ROOT, origin)))
        if self.level <= 1:
            return file
        return ("" if self.path == origin else file) + "#" + self.anchor


def parts(path, text):
    """The parts of a page, in order. The anchors are the ones GitHub and the site give."""
    found, seen, fenced, at = [], {}, False, 0
    for line in text.split("\n"):
        if line.lstrip().startswith(("```", "~~~")):
            fenced = not fenced
        head = None if fenced else re.match(r"(#{1,6}) +(.*?)\s*$", line)
        if head:
            shown = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", head.group(2))
            slug = re.sub(r"[^\w\- ]", "", shown.lower().replace("`", "")).replace(" ", "-")
            count = seen.get(slug, 0)
            seen[slug] = count + 1
            found.append(Part(path, len(head.group(1)), head.group(2), slug if count == 0 else f"{slug}-{count}", at, at + len(line) + 1))
        at += len(line) + 1
    for at, part in enumerate(found):
        part.next = found[at + 1].start if at + 1 < len(found) else len(text)
        part.end = next((other.start for other in found[at + 1:] if other.level <= part.level), len(text))
        part.parent = next((other for other in reversed(found[:at]) if other.level < part.level), None)
    return found


_book = {}
_examples = {}


def book():
    """{path: (text, parts)} for every page of docs/."""
    if not _book:
        for path in sorted(book_pages()):
            text = read(path)
            _book[path] = (text, parts(path, text))
    return _book


def children(part):
    return [other for other in book()[part.path][1] if other.parent is part]


def text_of(part):
    return book()[part.path][0][part.start:part.end]


def body_of(part):
    """A part's own text and its sub-sections', without its heading."""
    return book()[part.path][0][part.body:part.end]


def example_of(part):
    """The example a part is the section or the page of, or None."""
    found = re.fullmatch(r"The `([\w-]+)` example", part.title)
    if found:
        return found.group(1)
    if part.level == 1 and part.path.startswith("docs/examples/") and not part.path.endswith("README.md"):
        return os.path.basename(part.path)[:-3]
    return None


def properties_of(part):
    """The properties a part is the section of: one ("The `Name` property"), or a family
    that belongs together and is explained together ("The `A`, `B` and `C` properties":
    the fields of one component, say). Empty when the part is no property's section."""
    found = re.fullmatch(r"The `(\w+)[^`]*` property", part.title)
    if found:
        return [found.group(1)]
    family = re.fullmatch(r"The ((?:`\w+[^`]*`(?:, | and )?)+) properties", part.title)
    if family:
        return re.findall(r"`(\w+)[^`]*`", family.group(1))
    return []


def property_of(part):
    """The property or name a part is the section of (the first, of a family), or None."""
    found = properties_of(part)
    if found:
        return found[0]
    if part.level > 1 and part.path not in INDEXES.values():
        return next((key for key, title in CONVENTIONS.items() if part.title == title), None)
    return None


def places(kind):
    """{name: part} for the examples or the properties that have a section or a page;
    for the features, {path#anchor: part}: every section with a "Used in" under it that
    is not a property's."""
    found = {}
    for path, (_, held) in book().items():
        for part in held:
            if kind == "features":
                if part.title == "Used in" and part.parent is not None and property_of(part.parent) is None:
                    found[f"{part.parent.path}#{part.parent.anchor}"] = part.parent
                continue
            names = [example_of(part)] if kind == "examples" else (properties_of(part) or [property_of(part)])
            for name in names:
                if name:
                    if name in found:
                        found[name + " (twice)"] = part
                    found[name] = found.get(name, part)
    return found


def owner(part):
    """The example a part is inside (itself, or a section above it), or None."""
    while part is not None:
        if example_of(part):
            return example_of(part)
        part = part.parent
    return None


# --- "Used in" and "Uses" ----------------------------------------------------------------------
def looked_for(text):
    """The words a "Used in" says to look for."""
    found = USED_IN.search(text + "\n")
    return re.findall(r"`([^`]+)`", found.group(2)) if found else []


def default_words(name):
    """What a property's "Used in" looks for when it does not say yet: its name in quotes."""
    special = {"LVL": ["file:assets/levels/LVL_*"], "COL": ["file:assets/collision/COL_*"], "PROP": ["file:assets/props/PROP_*"],
               "CH": ["file:assets/characters/CH_*"], "DEV": ['"DEV_'], "LOD-names": ['"_LOD', "lods_from_names"], "full-png": ["file:.full.png"],
               "marker-names": [".marker", ".markers"], "animation-names": [".animation"], "bone-names": ["BoneAttachment", "BoneMask", ".entity_named"],
               "Event": ['"Event.'], "your-own": [".property", ".property_with", "Properties"]}
    return special.get(name, [f'"{name}"'])


def uses(words):
    """{example: [(word, file, line)]} for the words a section looks for."""
    found = {}
    for word in words:
        for name in example_names():
            where = find_word(word, name)
            if where:
                found.setdefault(name, []).append((word, where[0], where[1]))
    return found


def where_words(hits, name=None):
    """"`Fog` at `examples/mist/src/lib.rs` line 233; `NoFog` at line 166"."""
    out, last = [], None
    for word, file, line in hits:
        path = f"examples/{name}/{file}" if name else file
        place = (f"`{path}` line {line}" if line else f"`{path}`") if file != last else (f"line {line}" if line else "the same file")
        out.append(f"the file {place}" if word.startswith("file:") else f"`{word}` {'at' if line else 'in'} {place}")
        last = file
    return "; ".join(out)


def used_in(part, old):
    """The text under a "Used in" heading, written again: the sentence that says what is
    looked for and the table. The third column and what is under the table are kept."""
    name = property_of(part.parent) if part.parent is not None else None
    family = properties_of(part.parent) if part.parent is not None else []
    words = [] if old.strip().startswith("Nothing to look for") else looked_for(old) or \
        ([word for one in family for word in default_words(one)] if family else default_words(name) if name else [])
    rest, examples = "", _examples or places("examples")
    if not words:
        body = NOT_USED
        rest = old.strip()[len(body.strip()):].strip() if old.strip().startswith(body.strip()) else old.strip()
    else:
        listed = ", ".join(f"`{word}`" for word in words[:-1]) + (" or " if len(words) > 1 else "") + f"`{words[-1]}`"
        found = uses(words)
        said = dict(re.findall(r"^\| \[`([\w-]+)`\]\([^)]*\) \|[^|]*\|([^|\n]*)\|[ \t]*$", old, re.M))

        def linked(example):
            return f"[`{example}`]({examples[example].link(part.path)})" if example in examples else f"`{example}`"

        rows = (["| Example | Where | What it does there |", "|---|---|---|"]
                + [f"| {linked(example)} | {where_words(hits, example)} | {said.get(example, '').strip()} |" for example, hits in sorted(found.items())]
                if found else ["**None.** No example's code or assets have it."])
        body = wrapped(f"Every example in which {listed} is found {USED_IN_NOTE}:") + "\n\n" + "\n".join(rows) + "\n"
        sentence = USED_IN.search(old + "\n")
        if sentence:
            rest = old[sentence.end():].lstrip("\n")
            rest = re.sub(r"\A(\|[^\n]*\n?)+", "", rest)
            rest = re.sub(r"\A\*\*None\.\*\*[^\n]*\n?", "", rest).strip()
        elif not old.strip().startswith("Nothing to look for"):
            rest = old.strip()
    return "\n" + body + ("\n" + rest + "\n" if rest else "") + "\n"


def uses_table(name, origin):
    """The table of an example's "Uses": every feature and every property found in it, each
    with a link to its section and where in the example it is. Written from the same search
    as the "Used in" of those sections."""
    rows = []
    for path, (text, held) in sorted(book().items()):
        for part in held:
            if part.title != "Used in" or part.parent is None:
                continue
            hits = [(word, *where) for word in looked_for(text[part.body:part.next]) for where in [find_word(word, name)] if where]
            if hits:
                rows.append(f"| [{part.parent.title}]({part.parent.link(origin)}) | {where_words(hits)} |")
    if not rows:
        return "No feature's or property's section finds its names in this example.\n"
    return "\n".join(["| Feature or property | Where in this example |", "|---|---|"] + rows) + "\n"


USES_TABLE = re.compile(r"\A\n*(?:(?:\|[^\n]*\n)+|No feature's or property's (?:page|section)[^\n]*\n)")


# --- The pages a new thing starts from ---------------------------------------------------------
def example_page(name):
    """An example's page, as it would stand in docs/ (links are from there)."""
    words, top = description(name), header(name)
    controls = [line.strip() for line in re.split(r"\n\s*\n", top)
                if re.match(r"\W*(Left stick|Right stick|The left stick|D-pad|The d-pad|START|SELECT|L1|R1|L2|R2|Cross|Circle|Square|Triangle|"
                            r"Nothing to steer|[✕○□△])", line.strip())]
    made = checks(name)
    types = engine_types(name)
    crates = [crate for crate in crates_used(name) if not crate.startswith("bevy_") or crate == "bevy_ps2"]
    picture = os.path.isfile(os.path.join(ROOT, "docs", "images", "examples", name + ".png"))
    console = "TODO: say whether its checks have passed on a real PlayStation 2. Until they have: Not run on a console yet."
    if re.search(r"not (been )?run on a (real )?console", top, re.I):
        console = "Not run on a console yet."
    out = [f"# The `{name}` example", "",
           "## What it shows", "", words or "TODO: one or two sentences on what the example shows.", "",
           "## Picture", "", f"![The example {name} on screen](images/examples/{name}.png)" if picture else
           "No picture yet: `./x gallery`, then `python3 tools/doc-shots/examples.py` makes one.", "",
           "## Run it", "", "| Where | Command |", "|---|---|", f"| In a window on a PC | `./x pc {name} --run` |",
           f"| In a browser | `./x web {name} --run` |", f"| On a console | `./x ps2 {name} --release --run` |",
           f"| Its checks | `./x pc {name} --test`, `./x web {name} --test`, `./x ps2 {name} --release --test` |", "",
           "## Controls", "", " ".join(" ".join(controls).split()) or "TODO: the controls, by the controller's buttons, or \"None: it runs by itself.\"", "",
           "## Its assets", "", "TODO: what is in `assets/`, how each file was made (the `make-assets.py` script, or the Blender file in `art/`), "
           "or \"None: everything is made in code.\"", "",
           "## A tour of the source", "",
           f"TODO: the source in reading order: which file, which system does what, and when it runs. Quote the parts that matter "
           f"under a line \"From `examples/{name}/src/lib.rs`:\" (tools/check-docs.py checks each quoted block against the file).", "",
           "## What it checks", ""]
    if made:
        out += [f"{len(made)} checks in its source (`./x pc {name} --test` runs them and prints each with `ok` or `FAIL`):", ""]
        out += [f"- {check}" for check in made]
    else:
        out.append("TODO: it has no `.check(` call; say what its run reports.")
    out += ["", "TODO: beside each check, what it proves.", "", "## Ideas to change", "",
            "TODO: three or four small edits and what each does. Only what you have tried, or what follows from code you read.", "",
            "| Change | What happens |", "|---|---|", "| TODO | |"]
    out += ["", "## Uses", "", "| Feature or property | Where in this example |", "|---|---|", "",
            "- **Engine types:** " + (", ".join(f"[`{kind}`](reference.md#{kind.lower()})" for kind in types) or "none of `bevy_ps2`") + "."
            + (f" Crates: {', '.join(f'`{crate}`' for crate in crates)}." if crates else ""),
            "", "## Console status", "", console, "", "## Files", ""] + files_of(name)
    out += ["", "## See also", "", "- TODO: examples close to it.",
            "- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.", ""]
    return "\n".join(out)


def property_page(name):
    read_by = [path for path in ("crates/bevy_ps2/src/scene.rs", "crates/bevy_ps2/src/aim.rs", "tools/gltf2scene.py", "tools/lod.py")
               if os.path.isfile(os.path.join(ROOT, path)) and re.search(rf'"{re.escape(name)}\b', read(path))]
    out = [f"# The `{name}` property", "",
           "## What it does", "", "TODO: one or two sentences." + (f" (It is read in {', '.join(f'`{path}`' for path in read_by)}.)" if read_by else ""), "",
           "## Where to put it in Blender", "",
           "TODO: on which kind of object (Object tab → Custom Properties → New), collection, material or file name. A property on a "
           "collection, a mesh or a material is not carried over.", "",
           "## Value and default", "", "| | |", "|---|---|", "| Value | TODO |", "| Default | TODO |", "",
           "## What it becomes in the game", "", "TODO: the component or resource, linked to its entry in [the reference](reference.md).", "",
           "## Example", "", "In Blender, on the object `TODO`:", "", "```text", f"{name} = TODO", "```", "",
           "## The same from code", "", "TODO: the component or call that does the same for something spawned in code, quoted from an example "
           "under a line \"From `examples/<name>/src/lib.rs`:\".", "",
           "## What the converter and the loader do", "", "TODO: where the value travels: the converter (`tools/gltf2scene.py`), the scene file, "
           "the loader (`crates/bevy_ps2/src/scene.rs`), and the function that decides.", "",
           "## Try changing", "", "| Change in Blender | What happens |", "|---|---|", "| TODO | |", "",
           "## Common mistakes", "", "- TODO: the mistake, and what you see.", "",
           "## Used in", "", "",
           "## Limits and messages", "", "- TODO: limits, and the lines the converter or the loader prints about it.",
           "- The exporter must have **Include → Custom Properties** on, or it does not arrive.", ""]
    return "\n".join(out)


def feature_page(shown_as):
    out = [f"# {shown_as}", "",
           "TODO: what it is and when you would want it, in two or three plain sentences.", "",
           "## Smallest example", "", "From `examples/TODO/src/lib.rs`:", "", "```rust", "// TODO: a few lines quoted from an example, never made up",
           "```", "", "TODO: a walk through the snippet: what each part does, in order, and what runs when.", "",
           "## Try changing", "", "Only what you have tried, or what follows from code you read (say which function decides it).", "",
           "| Change | What you see | What a check reports |", "|---|---|---|", "| TODO | | |", "",
           "## Common mistakes", "", "- TODO: the mistake, and its symptom (\"nothing appears: you forgot X\").", "",
           "## Used in", "", "Every example in which `TODO` is found " + USED_IN_NOTE + ":", "", "",
           "## Cost and limits", "", "- Console status: TODO: \"run on a real PlayStation 2\", or \"built for the console, not run on one yet\".",
           "- TODO: capacities, what it costs, what is not there.", ""]
    return "\n".join(out)


def moved(text, deeper, prefix):
    """A page's text with its headings `deeper` levels down and its links to files of
    docs/ led from another folder (`prefix` is the way from that folder to docs/)."""
    out, fenced = [], False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            fenced = not fenced
        if not fenced:
            if line.startswith("#"):
                line = "#" * deeper + line
            if prefix:
                line = re.sub(r"(\]\()(?![a-z]+:|#)", r"\1" + prefix, line)
        out.append(line)
    return "\n".join(out)


# --- What the sections must have ---------------------------------------------------------------
def structure():
    """What is wrong with the sections of examples, properties and features: a list of lines."""
    wrong, looked_at = [], set()
    for kind in ("examples", "properties", "features"):
        for name, part in sorted(places(kind).items()):
            where = f"{part.path}: \"{part.title}\""
            if kind == "properties" and len(properties_of(part)) > 1:
                if (part.path, part.anchor) in looked_at:
                    continue
                looked_at.add((part.path, part.anchor))
                values = next((text_of(child) for child in children(part) if child.title == "Value and default"), "")
                for one in properties_of(part):
                    if not re.search(rf"^\| `{re.escape(one)}[^`]*` \|", values, re.M):
                        wrong.append(f"{where}: its \"Value and default\" has no row for `{one}` (a family's table has a row for "
                                     "each property: | `Name` | value | default | what it does |)")
            if name.endswith(" (twice)"):
                wrong.append(f"{where} is in the book twice: an example or a property has one section, in one chapter")
                continue
            found = [child.title for child in children(part)]
            own_page = kind == "examples" and part.level == 1
            wanted = SECTIONS[kind]
            needed = [h for h in (wanted if own_page else NEEDED[kind]) if h not in OPTIONAL[kind]]
            known = [heading for heading in found if heading in wanted]
            if known != [heading for heading in wanted if heading in known]:
                wrong.append(f"{where}: its sub-sections must come in this order: {' · '.join(wanted)}")
            if own_page and [h for h in found if h not in wanted]:
                wrong.append(f"{where}: sub-sections that an example's page does not have: {', '.join(h for h in found if h not in wanted)}")
            lacking = [heading for heading in needed if heading not in found]
            if lacking:
                wrong.append(f"{where}: it has no sub-section {', '.join(repr(h) for h in lacking)} (a heading one level under its own)")
            whole = text_of(part)
            for child in children(part):
                if child.title in ("Try changing", "Ideas to change") and not re.search(r"^\|", text_of(child), re.M):
                    wrong.append(f"{where}: its \"{child.title}\" has no table of changes and what each does")
            if any(heading in found for heading in ("How it works", "A tour of the source")) and not quotes(whole):
                wrong.append(f"{where}: it quotes no code from the repository (a line \"From `examples/<name>/src/lib.rs`:\" above a code block)")
            if kind == "examples" and f"./x pc {name}" not in whole:
                wrong.append(f"{where}: it does not say how to run it (`./x pc {name} --run`)")
            if kind == "examples" and os.path.isfile(os.path.join(ROOT, "docs", "images", "examples", name + ".png")) \
                    and f"images/examples/{name}.png" not in whole:
                wrong.append(f"{where}: it does not show its picture, docs/images/examples/{name}.png")
    for path, (text, _) in sorted(book().items()):
        if "TODO" in text and path not in ("docs/ROADMAP.md",) and not path.startswith("docs/reports/"):
            outside = "\n".join(text.split("```")[0::2])
            if re.search(r"\bTODO\b", outside):
                wrong.append(f"{path}: {len(re.findall(r'TODO', outside))} TODO left to fill in")
    return wrong


def unshown(kind):
    """The properties (or features) whose "Used in" finds no example."""
    found = []
    for name, part in sorted(places(kind).items()):
        used = next((child for child in children(part) if child.title == "Used in"), None)
        if used is not None and not re.search(r"^\| \[?`", text_of(used), re.M) and "Nothing to look for" not in text_of(used):
            found.append(part.title if kind == "features" else name)
    return found


# --- The indexes ----------------------------------------------------------------------------
def shown_by(part, origin):
    """The examples of a property's "Used in" table, as links from the page `origin`."""
    examples = _examples or places("examples")
    table = next((text_of(child) for child in children(part) if child.title == "Used in"), "")
    names = [name for name in re.findall(r"^\| \[`([\w-]+)`\]", table, re.M) if name in examples]
    return ", ".join(f"[`{name}`]({examples[name].link(origin)})" for name in names) or "none yet"


def index(kind, text):
    """An index (the table of every example, property or feature) brought in step: a row
    whose link leads to no such section goes, a section without a row gets one under
    "Not sorted yet", and an example's row is led to where its section is now."""
    path, found = INDEXES[kind], places(kind)
    if kind == "properties":   # a family of properties has one section, so one row: under its first name
        first = {}
        for name, part in sorted(found.items()):
            first.setdefault((part.path, part.anchor, name.endswith(" (twice)")), name)
        found = {name: found[name] for name in first.values()}
    targets = {}
    for name, part in found.items():
        if not name.endswith(" (twice)"):
            targets[(part.path, part.anchor)] = name
            if part.level == 1:
                targets[(part.path, "")] = name
    seen, out = set(), []
    for line in text.rstrip("\n").split("\n"):
        row = re.match(r"\| \[([^\]]*)\]\(([^)]*)\)", line)
        if not row:
            out.append(line)
            continue
        file, _, anchor = row.group(2).partition("#")
        to = (os.path.normpath(os.path.join(os.path.dirname(path), file)) if file else path, anchor)
        name = targets.get(to)
        if kind == "examples":
            # An example's row is known by its name, wherever its link leads.
            name = row.group(1).strip("`") if row.group(1).strip("`") in found else None
            if name:
                line = line[:row.start(2)] + found[name].link(path) + line[row.end(2):]
        if name and kind == "properties":
            # The last column says which examples show the property: those of its "Used in".
            line = line.rstrip().rstrip("|").rstrip().rsplit(" | ", 1)[0] + f" | {shown_by(found[name], path)} |"
        if name and kind == "features" and re.search(r"\|\s*(none yet\s*)?\|\s*$", line):
            # A feature's row with no example named yet, or "none yet", gets those of its "Used in".
            line = line.rstrip().rstrip("|").rstrip().rsplit(" |", 1)[0] + f" | {shown_by(found[name], path)} |"
        if name and name not in seen:
            seen.add(name)
            out.append(line)
    missing = [name for name in sorted(found, key=str.lower) if name not in seen and not name.endswith(" (twice)")]
    if missing:
        if f"## {UNSORTED}" not in out:
            out += ["", f"## {UNSORTED}", "", KINDS[kind][1].split("\n")[0], KINDS[kind][1].split("\n")[1]]
        for name in missing:
            part = found[name]
            label = f"`{name}`" if kind == "examples" else part.title
            words = description(name) if kind == "examples" and os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")) \
                else first_sentence(body_of(part))
            cells = "| | " if kind == "properties" else ""   # its value and what it is put on: written by hand
            run = f"| `./x pc {name} --run` " if kind == "examples" else ""
            out.append(f"| [{label}]({part.link(path)}) {cells}| {words.replace('|', chr(92) + '|')} {run}| |")
    return "\n".join(out) + "\n"


def reindex(check=False, only=None):
    """Brings every "Used in", every example's "Uses" and the three indexes in step.
    Returns the pages that changed (or, with `check`, that would). With `only`, no other
    page than that one is written (for several people at work on different chapters)."""
    changed = []

    def write(path, new):
        if only and path not in only.split(","):
            return
        if new != book()[path][0]:
            if path not in changed:
                changed.append(path)
            if check:
                _book[path] = (new, parts(path, new))
            else:
                open(os.path.join(ROOT, path), "w", encoding="utf-8").write(new)
                _book[path] = (new, parts(path, new))

    _book.clear()
    _examples.clear()
    _examples.update(places("examples"))
    for path in sorted(book()):
        text, held = book()[path]
        for part in reversed(held):
            if part.title == "Used in" and part.parent is not None:
                text = text[:part.body] + used_in(part, text[part.body:part.next]) + text[part.next:]
        write(path, text)
    for path in sorted(book()):
        text, held = book()[path]
        for part in reversed(held):
            name = owner(part)
            if part.title == "Uses" and name and os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")):
                body = text[part.body:part.next]
                if USES_TABLE.match(body):
                    body = USES_TABLE.sub(lambda _: "\n" + uses_table(name, path), body, count=1)
                    text = text[:part.body] + body + text[part.next:]
        write(path, text)
    for kind, path in INDEXES.items():
        if path in book():
            write(path, index(kind, book()[path][0]))
    return changed


def insert(chapter, kind, text):
    """Puts a new section at the end of a chapter's group of such sections (or at its end)."""
    old = read(chapter)
    held = parts(chapter, old)
    groups = {"examples": "The examples of this chapter", "properties": "The Blender properties and names of this chapter",
              "features": "The features of this chapter, one by one"}
    group = next((part for part in held if part.level == 2 and part.title == groups[kind]), None)
    at = group.end if group else len(old)
    new = old[:at].rstrip("\n") + "\n\n" + wrapped(moved(text, 2 if group else 1, "")).rstrip("\n") + "\n" + ("\n" + old[at:] if old[at:].strip() else "")
    open(os.path.join(ROOT, chapter), "w", encoding="utf-8").write(new)


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = dict(a[2:].split("=", 1) if "=" in a else (a[2:], "") for a in sys.argv[1:] if a.startswith("--"))
    if not arguments or "help" in options or arguments[0] not in ("example", "property", "feature", "index", "quotes"):
        sys.exit(__doc__)
    if arguments[0] == "quotes":
        wrong = [line for path in sorted(book_pages()) if path in options.get("only", path).split(",") for line in check_quotes(path, fix=True)]
        print("\n".join(wrong) if wrong else "quotes: every quoted block is in its file; line numbers are right")
        sys.exit(1 if wrong else 0)
    if arguments[0] == "index":
        changed = reindex(check="check" in options, only=options.get("only"))
        if "check" in options:
            for path in changed:
                print(f"{path} is not in step with the examples: run tools/doc-page.py index")
            sys.exit(1 if changed else 0)
        print("index: " + (", ".join(changed) + " rewritten" if changed else "nothing to change"))
        return
    if len(arguments) != 2:
        sys.exit(__doc__)
    kind = {"example": "examples", "property": "properties", "feature": "features"}[arguments[0]]
    name = arguments[1].rstrip("/").split("/")[-1].removesuffix(".md")
    if kind != "features" and name in places(kind):
        part = places(kind)[name]
        sys.exit(f"doc-page: `{name}` has its section already: {part.path}, \"{part.title}\"")
    if kind == "examples" and not os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")):
        sys.exit(f"doc-page: there is no example examples/{name}")
    text = example_page(name) if kind == "examples" else property_page(name) if kind == "properties" else feature_page(arguments[1])
    if "page" in options:
        if kind != "examples":
            sys.exit("doc-page: only an example (a whole small game) has a page of its own; give --chapter=docs/<chapter>.md")
        path = f"docs/examples/{name}.md"
        open(os.path.join(ROOT, path), "w", encoding="utf-8").write(wrapped(moved(text, 0, "../")))
    else:
        path = options.get("chapter", "")
        if not os.path.isfile(os.path.join(ROOT, path)) or not path.startswith("docs/"):
            chapters = sorted(path for path in book() if path.count("/") == 1)
            sys.exit(f"doc-page: say which chapter it belongs to: --chapter=docs/<chapter>.md (one of: {', '.join(p[5:] for p in chapters)})"
                     + ("; or --page for a whole small game, which has a page of its own" if kind == "examples" else ""))
        insert(path, kind, text)
    reindex()
    print(f"{path}: the section for `{name}` is written, with every TODO to fill in; "
          f"its row is under \"{UNSORTED}\" in {INDEXES[kind]}: move it to its category.")
    if kind == "examples":
        print(f"Still to do by hand: a row for `{name}` in a table of README.md's Examples section.")
    elif kind == "features":
        print("Still to do by hand: a link to the section in the feature's row of README.md's Features table.")
    else:
        print("Still to do by hand: a row in the compact table of docs/BLENDER.md.")
    print("Then: python3 tools/check-docs.py")


if __name__ == "__main__":
    main()
