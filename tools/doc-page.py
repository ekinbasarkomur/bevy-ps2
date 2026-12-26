#!/usr/bin/env python3
"""Starts a short page of the book and keeps the three indexes of short pages in step.

    tools/doc-page.py example <name> [--category="Collision and movement"]
    tools/doc-page.py property <Name> [--category="Level and spawning"]
    tools/doc-page.py feature <slug> [--title="Fog by distance"] [--category="Lighting and effects"]
    tools/doc-page.py index [--check]

The book has three folders of short pages, each with fixed sub-sections:

    docs/examples/<name>.md     one page per example program in examples/<name>
    docs/properties/<Name>.md   one page per Blender custom property or naming convention
    docs/features/<slug>.md     one page per feature of the engine

`example`, `property` and `feature` write the page with everything that can be read from
the repository filled in (an example's description, its header's controls, its checks,
the engine's types it uses, its files; where a property is read; which examples name a
feature) and a line `TODO: ...` wherever a person must write. tools/check-docs.py fails
while a TODO is left. An existing page is not overwritten (`--force` does).

Every page says which category of its folder it is in, on its `Category:` line. `index`
(which the three commands above run when they are done) reads those lines and rewrites
the tables of docs/examples/README.md, docs/features/README.md and
docs/properties/README.md: a page without a row gets one at the end of its category's
table, a row whose page is gone is taken out, and each row's words are taken from its
page (the first sentence of its first section). The order of the rows is kept, so move a
row by hand to put it where it reads best. It also writes, in every example's page,
which features and properties name that example (the lines `- **Features:**` and
`- **Properties:**` of its "Uses"). `index --check` changes nothing and fails if
anything would change: tools/check-docs.py runs it.

A new category: write it on the page's `Category:` line (or give `--category=`); the
index gets a heading for it at its end.
"""
import os
import re
import sys
import textwrap

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The fixed sub-sections of each kind of page, in order. tools/check-docs.py reads these.
SECTIONS = {
    "examples": ["What it shows", "Picture", "Run it", "Controls", "What it checks", "Uses", "Console status", "Files", "See also"],
    "properties": ["What it does", "Where to put it in Blender", "Value and default", "What it becomes in the game", "Example", "Shown by",
                   "Limits and messages"],
    "features": ["What it is", "Turn it on", "Smallest example", "Settings and defaults", "Blender properties", "Example program",
                 "Cost and limits", "Guide and reference"],
}
# What each folder's pages are called in its index, and the columns of the index's tables.
KINDS = {
    "examples": ("Examples", "| Example | What it shows | Picture |\n|---|---|---|"),
    "properties": ("Properties", "| Property or name | What it does | Shown by |\n|---|---|---|"),
    "features": ("Features", "| Feature | What it is | Example program |\n|---|---|---|"),
}
NO_EXAMPLE = {"features": "None yet.", "properties": "No example shows this yet."}


def read(*parts):
    return open(os.path.join(ROOT, *parts), encoding="utf-8").read()


def pages(kind):
    """The names of a folder's pages (without .md), its index left out."""
    folder = os.path.join(ROOT, "docs", kind)
    return sorted(name[:-3] for name in os.listdir(folder) if name.endswith(".md") and name != "README.md") if os.path.isdir(folder) else []


def section(text, heading):
    """The text under a `## heading` of a page, to the next `## ` (code blocks left whole)."""
    found = re.search(rf"^## {re.escape(heading)}[ \t]*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    return found.group(1).strip() if found else ""


def category(text):
    """The category a page says it is in: `Category: [Examples](README.md) › Sound`."""
    found = re.search(r"^Category: \[[^\]]+\]\(README\.md\) › (.+?)\s*$", text, re.M)
    return found.group(1) if found else None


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


def linked(text, folder):
    """The pages of ../<folder>/ a piece of Markdown links to, in order, each once."""
    found = []
    for name in re.findall(rf"\]\(\.\./{folder}/([\w.-]+)\.md(?:#[\w-]*)?\)", text):
        if name not in found and name != "README":
            found.append(name)
    return found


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
    # Properties a component of the engine is made from when a game registers it
    # (`impl FromProperty for AimTarget` reads "AimTarget" and, beside it, "AimHeight").
    for path in sorted(os.listdir(os.path.join(ROOT, "crates", "bevy_ps2", "src"))):
        source = read("crates", "bevy_ps2", "src", path).split("\nmod tests")[0] if path.endswith(".rs") else ""
        for made in re.finditer(r"^impl (?:crate::)?FromProperty for (\w+) \{(.*?)^\}", source, re.M | re.S):
            found.add(made.group(1))
            found.update(re.findall(r'\.(?:number|text|has|is_on)\("([A-Z]\w*)"\)', made.group(2)))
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


def shown_by(text):
    """The examples a property's page says show it (none, if it begins by saying none does:
    what follows then names examples that use the same thing from code)."""
    part = section(text, "Shown by")
    return [] if part.startswith(NO_EXAMPLE["properties"]) else linked(part, "examples")


def wrapped(text):
    """A page's long lines folded at 90 characters, as the book's pages are written. Tables,
    headings, pictures, code and the two lines `index` rewrites are left whole."""
    out, fenced = [], False
    for line in text.split("\n"):
        if line.startswith("```"):
            fenced = not fenced
        if fenced or len(line) <= 92 or line.startswith(("|", "#", "![", "- **Features:**", "- **Properties:**")):
            out.append(line)
        else:
            out.extend(textwrap.wrap(line, 90, subsequent_indent="  " if line.startswith("- ") else "", break_long_words=False, break_on_hyphens=False))
    return "\n".join(out)


# --- The pages ------------------------------------------------------------------------------
def uses_lines(name):
    """The two lines of an example's "Uses" that are read from the other pages: the
    features and the properties whose pages name this example."""
    features = [(slug, title(read("docs", "features", slug + ".md"))) for slug in pages("features")
                if name in linked(section(read("docs", "features", slug + ".md"), "Example program"), "examples")]
    properties = [(prop, title(read("docs", "properties", prop + ".md"))) for prop in pages("properties")
                  if name in shown_by(read("docs", "properties", prop + ".md"))]
    return ("- **Features:** " + (", ".join(f"[{shown}](../features/{slug}.md)" for slug, shown in features) or "none of the features' pages names this example."),
            "- **Properties:** " + (", ".join(f"[{shown}](../properties/{prop}.md)" for prop, shown in properties)
                                    or "none: it reads no custom property from Blender."))


def example_page(name, group):
    words, top = description(name), header(name)
    # The header's paragraphs that begin with a control ("Left stick or d-pad: walk").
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
    features, properties = uses_lines(name)
    out = [f"# `{name}`", "", f"Category: [Examples](README.md) › {group}", "",
           "## What it shows", "", words or "TODO: one or two sentences on what the example shows.", "",
           "## Picture", "", f"![The example {name} on screen](../images/examples/{name}.png)" if picture else
           "No picture yet: `./x gallery`, then `python3 tools/doc-shots/examples.py` makes one.", "",
           "## Run it", "", "| Where | Command |", "|---|---|", f"| In a window on a PC | `./x pc {name} --run` |",
           f"| In a browser | `./x web {name} --run` |", f"| On a console | `./x ps2 {name} --release --run` |",
           f"| Its checks | `./x pc {name} --test`, `./x web {name} --test`, `./x ps2 {name} --release --test` |", "",
           "## Controls", "", " ".join(" ".join(controls).split()) or "TODO: the controls, by the controller's buttons, or \"None: it runs by itself.\"", "",
           "## What it checks", ""]
    if made:
        out += [f"{len(made)} checks in its source (`./x pc {name} --test` runs them and prints each with `ok` or `FAIL`):", ""]
        out += [f"- {check}" for check in made]
    else:
        out.append("TODO: it has no `.check(` call; say what its run reports.")
    out += ["", "## Uses", "", features, properties,
            "- **Engine types:** " + (", ".join(f"[`{kind}`](../reference.md#{kind.lower()})" for kind in types) or "none of `bevy_ps2`") + "."
            + (f" Crates: {', '.join(f'`{crate}`' for crate in crates)}." if crates else ""),
            "- **Assets:** " + ("see Files below. TODO: say how they are made." if os.path.isdir(os.path.join(ROOT, "examples", name, "assets"))
                                else "none: everything is made in code."),
            "", "## Console status", "", console, "", "## Files", ""] + files_of(name)
    out += ["", "## See also", "", "- TODO: the guide of its feature, and examples close to it.",
            "- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.", ""]
    return "\n".join(out)


def property_page(name, group):
    shown = where_named(name)
    read_by = [path for path in ("crates/bevy_ps2/src/scene.rs", "crates/bevy_ps2/src/aim.rs", "tools/gltf2scene.py", "tools/lod.py")
               if os.path.isfile(os.path.join(ROOT, path)) and re.search(rf'"{re.escape(name)}\b', read(path))]
    out = [f"# `{name}`", "", f"Category: [Properties](README.md) › {group}", "",
           "## What it does", "", "TODO: one or two sentences." + (f" (It is read in {', '.join(f'`{path}`' for path in read_by)}.)" if read_by else ""), "",
           "## Where to put it in Blender", "",
           "TODO: on which kind of object (Object tab → Custom Properties → New), collection, material or file name. A property on a "
           "collection, a mesh or a material is not carried over.", "",
           "## Value and default", "", "| | |", "|---|---|", "| Value | TODO |", "| Default | TODO |", "",
           "## What it becomes in the game", "", "TODO: the component or resource, linked to its entry in [the reference](../reference.md) "
           "and to its feature's page in [Features](../features/README.md).", "",
           "## Example", "", "In Blender, on the object `TODO`:", "", "```text", f"{name} = TODO", "```", "", "In Rust:", "", "```rust", "// TODO", "```", "",
           "## Shown by", ""]
    out += [f"- [`{example}`](../examples/{example}.md): TODO: how it uses the property." for example in shown] or [NO_EXAMPLE["properties"]]
    out += ["", "## Limits and messages", "", "- TODO: limits, and the lines the converter or the loader prints about it.",
            "- The exporter must have **Include → Custom Properties** on, or it does not arrive.", ""]
    return "\n".join(out)


def feature_page(slug, group, shown_as):
    out = [f"# {shown_as}", "", f"Category: [Features](README.md) › {group}", "",
           "## What it is", "", "TODO: two or three sentences.", "",
           "## Turn it on", "", "TODO: the component, resource, plugin or cargo feature that switches it on. Say \"it costs nothing unless used\" "
           "where a game without it has none of its code.", "",
           "## Smallest example", "", "```rust", "// TODO: a few lines", "```", "",
           "## Settings and defaults", "", "| Setting | Default | What it is |", "|---|---|---|", "| TODO | | |", "",
           "## Blender properties", "", "TODO: links to the pages in [Properties](../properties/README.md) that drive it, or \"None: this is set in code.\"", "",
           "## Example program", ""]
    named = [name for name in pages("examples") if f"../features/{slug}.md" in read("docs", "examples", name + ".md")]
    folder = os.path.isfile(os.path.join(ROOT, "examples", slug, "Cargo.toml"))
    if folder and slug not in named:
        named.insert(0, slug)
    out += [f"- [`{name}`](../examples/{name}.md): TODO: what it shows of the feature." for name in named] or [NO_EXAMPLE["features"]]
    out += ["", "## Cost and limits", "", "- Console status: TODO: \"run on a real PlayStation 2\", or \"built for the console, not run on one yet\".",
            "- TODO: capacities, what it costs, what is not there.", "",
            "## Guide and reference", "", "- Guide: TODO: a link to the guide's section.",
            "- Reference: TODO: links to the entries in [the reference](../reference.md).", "- Related features: TODO", ""]
    return "\n".join(out)


# --- The indexes ----------------------------------------------------------------------------
def row(kind, name, text):
    """A page's row in its folder's index, made from the page."""
    if kind == "examples":
        picture = os.path.isfile(os.path.join(ROOT, "docs", "images", "examples", name + ".png"))
        return (f"| [`{name}`]({name}.md) | {first_sentence(section(text, 'What it shows'))} | "
                + (f'<img src="../images/examples/{name}.png" width="128" alt="{name}">' if picture else "") + " |")
    examples = shown_by(text) if kind == "properties" else linked(section(text, "Example program"), "examples")
    shown = ", ".join(f"[`{example}`](../examples/{example}.md)" for example in examples) or "none yet"
    return f"| [{title(text)}]({name}.md) | {first_sentence(section(text, SECTIONS[kind][0]))} | {shown} |"


def index(kind, text, texts):
    """A folder's index with its tables brought in step with the folder's pages. The
    index is: an opening, then `## Category` headings each with one table, then anything
    after a `## ` heading that no page names as its category."""
    wanted = {name: category(page) or "Not sorted yet" for name, page in texts.items()}
    lines, out, seen, current, at = text.rstrip("\n").split("\n"), [], set(), None, 0
    groups = [line[3:].strip() for line in lines if line.startswith("## ")]
    head = KINDS[kind][1].split("\n")

    def close(group):
        """The rows of a category whose pages have no row yet, at the end of its table."""
        missing = [name for name in sorted(wanted, key=str.lower) if wanted[name] == group and name not in seen]
        if missing and not any(line.startswith("|") for line in out[-1:]):
            while out and not out[-1].strip():
                out.pop()
            out.extend([""] + head)
        for name in missing:
            out.append(row(kind, name, texts[name]))
            seen.add(name)

    while at < len(lines):
        line = lines[at]
        if line.startswith("## "):
            if current in wanted.values():
                trailing = []
                while out and not out[-1].strip():
                    trailing.append(out.pop())
                close(current)
                out.extend(trailing or [""])
            current = line[3:].strip()
            out.append(line)
        elif line.startswith("|") and current:
            found = re.match(r"\| \[[^\]]*\]\(([\w.-]+)\.md\) \|", line)
            if found:
                name = found.group(1)
                if wanted.get(name) == current and name not in seen:      # else: gone, moved, or twice
                    out.append(row(kind, name, texts[name]))
                    seen.add(name)
            else:
                out.append(line)
        else:
            out.append(line)
        at += 1
    if current in wanted.values():
        while out and not out[-1].strip():
            out.pop()
        close(current)
    for group in sorted(set(wanted.values()) - set(groups)):
        out.extend(["", f"## {group}", ""] + head)
        close(group)
    # A table left with no rows goes, with its heading's empty table.
    text = "\n".join(out) + "\n"
    # A category left with no page goes: its heading with the empty table under it.
    text = re.sub(r"^## [^\n]*\n\n" + re.escape(KINDS[kind][1]) + r"\n(?!\|)\n*", "", text, flags=re.M)
    return re.sub(re.escape(KINDS[kind][1]) + r"\n(?!\|)", "", text).rstrip("\n") + "\n"


def reindex(check=False):
    """Brings the three indexes and the examples' "Uses" lines in step. Returns what
    changed (or, with `check`, what would)."""
    changed = []

    def write(path, new):
        old = read(path) if os.path.isfile(os.path.join(ROOT, path)) else ""
        if new != old:
            changed.append(path)
            if not check:
                open(os.path.join(ROOT, path), "w", encoding="utf-8").write(new)

    for name in pages("examples"):
        path = os.path.join("docs", "examples", name + ".md")
        text = read(path)
        features, properties = uses_lines(name)
        new = re.sub(r"^- \*\*Features:\*\*.*$", lambda _: features, text, count=1, flags=re.M)
        new = re.sub(r"^- \*\*Properties:\*\*.*$", lambda _: properties, new, count=1, flags=re.M)
        write(path, new)
    for kind in KINDS:
        path = os.path.join("docs", kind, "README.md")
        if not os.path.isfile(os.path.join(ROOT, path)):
            continue
        texts = {name: read("docs", kind, name + ".md") for name in pages(kind)}
        write(path, index(kind, read(path), texts))
    return changed


def main():
    arguments = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = dict(a[2:].split("=", 1) if "=" in a else (a[2:], "") for a in sys.argv[1:] if a.startswith("--"))
    if not arguments or "help" in options or arguments[0] not in ("example", "property", "feature", "index"):
        sys.exit(__doc__)
    if arguments[0] == "index":
        changed = reindex(check="check" in options)
        if "check" in options:
            for path in changed:
                print(f"{path} is not in step with the pages: run tools/doc-page.py index")
            sys.exit(1 if changed else 0)
        print("index: " + (", ".join(changed) + " rewritten" if changed else "nothing to change"))
        return
    if len(arguments) != 2:
        sys.exit(__doc__)
    kind = {"example": "examples", "property": "properties", "feature": "features"}[arguments[0]]
    name = arguments[1].rstrip("/").split("/")[-1].removesuffix(".md")
    group = options.get("category") or "Not sorted yet"
    path = os.path.join(ROOT, "docs", kind, name + ".md")
    if os.path.exists(path) and "force" not in options:
        sys.exit(f"doc-page: docs/{kind}/{name}.md is there already (--force writes it again)")
    if kind == "examples":
        if not os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")):
            sys.exit(f"doc-page: there is no example examples/{name}")
        text = example_page(name, group)
    elif kind == "properties":
        text = property_page(name, group)
    else:
        text = feature_page(name, group, options.get("title") or name.replace("-", " ").capitalize())
    text = wrapped(text)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)
    reindex()
    left = text.count("TODO")
    print(f"docs/{kind}/{name}.md written, in the category \"{group}\" of docs/{kind}/README.md; {left} TODO to fill in.")
    if group == "Not sorted yet":
        categories = [line[3:].strip() for line in read("docs", kind, "README.md").split("\n") if line.startswith("## ")]
        print("Put it in a category: change its `Category:` line to one of: " + "; ".join(c for c in categories if c != group)
              + " (or a new one), then run tools/doc-page.py index.")
    if kind == "examples":
        print(f"Still to do by hand: a row for `{name}` in a table of README.md's Examples section; "
              "a link to this page from the \"Example program\" of each feature it shows (docs/features/), then tools/doc-page.py index.")
    elif kind == "features":
        print("Still to do by hand: a link to this page in the feature's row of README.md's Features table.")
    else:
        print("Still to do by hand: a row in the compact table of docs/BLENDER.md.")
    print("Then: python3 tools/check-docs.py")


if __name__ == "__main__":
    main()
