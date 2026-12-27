#!/usr/bin/env python3
"""Checks this repository's Markdown documentation. Usage: tools/check-docs.py [--web] [--list]

Links: for every `[text](target)` and `![alt](target)` in every `.md` file, a relative
target must be a file or folder that exists, and a `#heading` part must be a heading of
the file it points into (as GitHub names headings). Links to the web are not fetched,
only listed with `--web`.

Reference: every type the `bevy_ps2` crate exports (the `pub use` lines and `pub struct`
in its lib.rs) must have a heading of its own in docs/reference.md. The same for the
library of game rules (crates/rules) and docs/rules-reference.md: every component,
message and set it exports has a heading there, and nothing else has.

Chapters: the book explains every example, Blender property and feature in a section of
a chapter by topic (tools/doc-page.py starts one, and says how each is known).
- Every folder in examples/ must have a section "The `<name>` example" in one chapter
  (or, a whole small game, a page docs/examples/<name>.md) and be in a table of
  README.md's "Examples" section.
- Every custom property the loader (crates/bevy_ps2/src/scene.rs), a component made from
  a property (`impl FromProperty`) or the converter (tools/gltf2scene.py, tools/lod.py)
  reads by name must have a section "The `<Name>` property" and be named in
  docs/blender/in-the-game.md (a page of the Blender guide); every name Blender must use has its section too.
- Every row of the table in README.md's "Features" section must link to a feature's
  section: a section of a chapter with a "Used in" under it.
- Each such section must have its sub-sections (the lists are in tools/doc-page.py), in
  order; an example's must say how to run it and show its picture; no `TODO` may be left
  anywhere in the book.
- Code the book quotes from the repository (a line "From `path`:" or "From `path`,
  lines 10-24:" above a code block, in any page of docs/) must still be in that file,
  line for line in order, and at those lines: `tools/doc-page.py quotes` writes moved
  line numbers again. A section with a "How it works" or "A tour of the source" must
  quote some.
- Every "Used in", every example's "Uses" and the three tables at the end of the book
  (docs/examples/README.md, docs/features.md, docs/properties.md) must be in step with
  the examples' code: `tools/doc-page.py index` writes them. No row may be left under
  "Not sorted yet".
- Every page that was folded into a chapter (tools/doc-moves.tsv) must lead to a page
  and heading that exist: the site keeps the old address alive from that list.
- Every such property must also be listed in tools/engine-properties.json, the table the
  converter's checks and the Blender add-on go by; and what that table lists of today's
  engine must be named in docs/blender/in-the-game.md.
- The properties the rules library describes (crates/rules) must have a section "The
  `<Name>` property" in a chapter and be named in docs/blender/in-the-game.md too, and
  must not be in the engine's table: they are the game's.

Settings: every cargo feature of a crate in crates/, and every environment variable the
build, the tools or a running game reads, must be named in docs/settings.md.

`--list` prints the properties, features and variables it found, to see what is checked,
and the features and properties that no example shows yet.

Exit status 1 if a link is dead or any of these is missing.
"""
import glob, os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINK = re.compile(r"!?\[[^\]\n]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)|<img src=\"([^\"]+)\"")
FENCE = re.compile(r"^(```|~~~)")


def tracked_markdown():
    try:
        out = subprocess.run(["git", "-C", ROOT, "ls-files", "-co", "--exclude-standard", "*.md"],
                             capture_output=True, text=True, check=True).stdout
        return [line for line in out.splitlines() if line]
    except (OSError, subprocess.CalledProcessError):
        return [os.path.relpath(os.path.join(folder, name), ROOT)
                for folder, _, names in os.walk(ROOT) if "target" not in folder
                for name in names if name.endswith(".md")]


def prose(path):
    """The file's lines outside code blocks, with inline code removed."""
    lines, inside = [], False
    for line in open(path, encoding="utf-8"):
        if FENCE.match(line.strip()):
            inside = not inside
            continue
        if not inside:
            lines.append(re.sub(r"`[^`\n]*`", "", line))
    return lines


def anchors(path):
    """The anchors GitHub gives a file's headings."""
    found, seen, inside = set(), {}, False
    for line in open(path, encoding="utf-8"):
        if FENCE.match(line.strip()):
            inside = not inside
        if inside or not line.startswith("#"):
            continue
        title = line.lstrip("#").strip()
        title = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", title)        # links: keep the text
        slug = re.sub(r"[^\w\- ]", "", title.lower().replace("`", "")).replace(" ", "-")
        count = seen.get(slug, 0)
        seen[slug] = count + 1
        found.add(slug if count == 0 else f"{slug}-{count}")
    return found


dead, web, checked = [], set(), 0
for name in sorted(tracked_markdown()):
    path = os.path.join(ROOT, name)
    for number, line in enumerate(prose(path), 1):
        for target in (written or picture for written, picture in LINK.findall(line)):
            if re.match(r"[a-z][a-z0-9+.-]*:", target):
                web.add(target)
                continue
            checked += 1
            file, _, anchor = target.partition("#")
            other = os.path.normpath(os.path.join(os.path.dirname(path), file)) if file else path
            if not os.path.exists(other):
                dead.append(f"{name}: {target}: no such file")
            elif anchor and other.endswith(".md") and anchor.lower() not in anchors(other):
                dead.append(f"{name}: {target}: no heading '{anchor}' in {os.path.relpath(other, ROOT)}")
# The reference must cover every public type of the plugin.
missing = []
library = open(os.path.join(ROOT, "crates/bevy_ps2/src/lib.rs"), encoding="utf-8").read()
exported = set()
for names in re.findall(r"^pub use [\w:]+::(?:\{([^}]*)\}|(\w+(?: as \w+)?));", library, re.M):
    for name in (names[0] or names[1]).split(","):
        name = name.strip().split(" as ")[-1]
        if name:
            exported.add(name)
exported.update(re.findall(r"^pub struct (\w+)", library, re.M))
reference = open(os.path.join(ROOT, "docs/reference.md"), encoding="utf-8").read()
described = set(re.findall(r"^###+ `(\w+)`", reference, re.M))
for name in sorted(exported - described):
    missing.append(name)
    print(f"docs/reference.md has no heading for `{name}`")
for name in sorted(described - exported):
    missing.append(name)
    print(f"docs/reference.md describes `{name}`, which bevy_ps2 does not export")
# And the library of game rules beside it, in a page of its own. (Its plugins are named
# in the entry of the rule they add, not in entries of their own.)
rules_source = open(os.path.join(ROOT, "crates/rules/src/lib.rs"), encoding="utf-8").read()
rules_exported = set(re.findall(r"^pub (?:struct|enum) (\w+)", rules_source, re.M))
for names in re.findall(r"^pub use \w+::(?:\{([^}]*)\}|(\w+));", rules_source, re.M):
    rules_exported.update(name.strip() for name in (names[0] or names[1]).split(",") if name.strip())
rules_page = open(os.path.join(ROOT, "docs/rules-reference.md"), encoding="utf-8").read()
rules_described = set(re.findall(r"^###+ `(\w+)`", rules_page, re.M))
plugins = {name for name in rules_exported if name.endswith("Plugin")}
for name in sorted(rules_exported - plugins - {"kind"} - rules_described):
    missing.append(name)
    print(f"docs/rules-reference.md has no heading for `{name}`")
for name in sorted(rules_described - rules_exported):
    missing.append(name)
    print(f"docs/rules-reference.md describes `{name}`, which crates/rules does not export")
for name in sorted(plugins | {"kind"}):
    if f"`{name}" not in rules_page:
        missing.append(name)
        print(f"docs/rules-reference.md does not name `{name}`")


def read(*parts):
    return open(os.path.join(ROOT, *parts), encoding="utf-8").read()


def named(text):
    """Everything a Markdown text names in `backticks` (the words inside them)."""
    return set(re.findall(r"[\w.<>-]+", " ".join(re.findall(r"`([^`\n]+)`", text))))


undocumented = []
# The short pages: one per example, property and feature (tools/doc-page.py has the rules).
import importlib.util
spec = importlib.util.spec_from_file_location("doc_page", os.path.join(ROOT, "tools", "doc-page.py"))
doc_page = importlib.util.module_from_spec(spec)
spec.loader.exec_module(doc_page)
examples = sorted(name for name in os.listdir(os.path.join(ROOT, "examples"))
                  if os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")))
section = re.search(r"^## Examples\n(.*?)^## ", read("README.md"), re.M | re.S)
in_tables = named("\n".join(line for line in (section.group(1) if section else "").splitlines() if line.startswith("|")))
places = {kind: doc_page.places(kind) for kind in ("examples", "properties", "features")}
for name in examples:
    if name not in in_tables:
        undocumented.append(f"README.md: the example `{name}` is in no table of the Examples section")
    if name not in places["examples"]:
        undocumented.append(f"the example `{name}` has no section in a chapter of docs/ (a heading \"The `{name}` example\": "
                            f"tools/doc-page.py example {name} --chapter=docs/<chapter>.md) and no page docs/examples/{name}.md")
for name, part in places["examples"].items():
    if name.split(" ")[0] not in examples:
        undocumented.append(f"{part.path}: \"{part.title}\" is about an example that is not in examples/")
# Every custom property the loader, a component or the converter reads has a section, and is in the Blender guide.
properties = doc_page.properties_read()
# The Blender guide is docs/BLENDER.md with its sub-pages in docs/blender/; the table of every property is in one of them.
blender = read("docs/blender/in-the-game.md")
for name in sorted(properties):
    if name not in places["properties"]:
        undocumented.append(f"the custom property `{name}` has no section in a chapter of docs/ (a heading \"The `{name}` property\": "
                            f"tools/doc-page.py property {name} --chapter=docs/<chapter>.md)")
    if f"`{name}" not in blender:
        undocumented.append(f"docs/blender/in-the-game.md (the table of every property and name) does not name the custom property `{name}`")
# The one table the tools go by (the converter's checks, the Blender add-on) has every
# one of them too, and names nothing of today's engine that the guide leaves out.
import json
table = json.loads(read("tools/engine-properties.json"))
listed = {entry["name"]: entry for entry in table["properties"]}
patterns = tuple(pattern["pattern"].split("<")[0] for pattern in table.get("patterns", []))
for name in sorted(properties):
    if name not in listed and not (patterns and (name + ".").startswith(patterns)):
        undocumented.append(f"tools/engine-properties.json does not list the custom property `{name}`")
for name, entry in sorted(listed.items()):
    if not entry.get("arrives_with") and f"`{name}" not in blender:
        undocumented.append(f"docs/blender/in-the-game.md does not name `{name}`, which tools/engine-properties.json lists")
# The rules library's properties are registered and described by the game that uses them:
# each has its section and is in the guide, and none is in the engine's table.
rules_properties = set()
for path in sorted(glob.glob(os.path.join(ROOT, "crates", "rules", "src", "*.rs"))):
    source = open(path, encoding="utf-8").read().split("\nmod tests")[0]
    rules_properties.update(re.findall(r'\bField::\w+\(\s*"([A-Z]\w*)"', source))
    rules_properties.update(re.findall(r'\.property(?:_in_scene)?::<[^(\n]*>\("([A-Z]\w*)"\)', source))
for name in sorted(rules_properties):
    if name not in places["properties"]:
        undocumented.append(f"the rules library's property `{name}` has no section in a chapter of docs/ (a heading \"The `{name}` property\")")
    if f"`{name}" not in blender:
        undocumented.append(f"docs/blender/in-the-game.md does not name the rules library's property `{name}`")
    if name in listed:
        undocumented.append(f"tools/engine-properties.json lists `{name}`, which is the rules library's")
for name in doc_page.CONVENTIONS:
    if name not in places["properties"]:
        undocumented.append(f"the name Blender must use, \"{doc_page.CONVENTIONS[name]}\", has no section with that heading in a chapter of docs/")
# Every row of README's feature table links to a feature's section: one with a "Used in" under it.
section = re.search(r"^## Features\n(.*?)^## ", read("README.md"), re.M | re.S)
rows = [line for line in (section.group(1) if section else "").splitlines() if line.startswith("|")][2:]
for line in rows:
    if not any(f"{target.partition('#')[0]}#{target.partition('#')[2].lower()}" in places["features"]
               for target in re.findall(r"\]\((docs/[\w./-]+\.md#[\w-]+)\)", line)):
        undocumented.append(f"README.md: the row \"{line[2:60].strip()}...\" of the Features table links to no section of a feature "
                            "(a section of a chapter with a \"Used in\" under it: tools/doc-page.py feature \"<title>\" --chapter=docs/<chapter>.md)")
# Each of those sections has its sub-sections; no TODO is left; the indexes have no row left unsorted.
undocumented.extend(doc_page.structure())
for kind, path in doc_page.INDEXES.items():
    if f"## {doc_page.UNSORTED}" in read(path):
        undocumented.append(f"{path}: rows are still under \"{doc_page.UNSORTED}\": move each to its category's table")
unshown = {kind: doc_page.unshown(kind) for kind in ("features", "properties")}
# The pages that were folded into chapters still lead somewhere.
for line in read("tools/doc-moves.tsv").splitlines():
    old, _, new = line.partition("\t")
    file, _, anchor = new.partition("#")
    if not os.path.isfile(os.path.join(ROOT, file)) or (anchor and anchor not in anchors(os.path.join(ROOT, file))):
        undocumented.append(f"tools/doc-moves.tsv: {old} leads to {new}, which is not there (a heading was renamed? write where it is now)")
# Code quoted from the repository is still in the file it is quoted from.
quoted = 0
for path in sorted(doc_page.book_pages()):
    quoted += len(doc_page.quotes(read(path)))
    undocumented.extend(doc_page.check_quotes(path))
for path in doc_page.reindex(check=True):
    undocumented.append(f"{path} is not in step with the examples (its \"Used in\", its \"Uses\" or its index rows): run tools/doc-page.py index")
# Every cargo feature and every environment variable is on the settings page.
settings = named(read("docs/settings.md"))
features = set()
for manifest in sorted(glob.glob(os.path.join(ROOT, "crates", "*", "Cargo.toml"))):
    block = re.search(r"^\[features\]\n(.*?)(?=^\[|\Z)", open(manifest, encoding="utf-8").read(), re.M | re.S)
    for feature in re.findall(r"^([\w-]+)\s*=", block.group(1) if block else "", re.M):
        features.add(feature)
        if feature != "default" and feature not in settings:
            undocumented.append(f"docs/settings.md does not name the cargo feature `{feature}` ({os.path.relpath(manifest, ROOT)})")
variables = set()
sources = [os.path.join(ROOT, "x")] + [path for pattern in ("tools/*", "tools/template-own/x", "web/*.js", "crates/*/src/**/*.rs")
                                       for path in glob.glob(os.path.join(ROOT, pattern), recursive=True) if os.path.isfile(path)]
for path in sources:
    try:
        text = open(path, encoding="utf-8").read()
    except UnicodeDecodeError:
        continue
    variables.update(re.findall(r'(?:var|var_os|option_env!)\("((?:PS2|BEVY_PS2)\w+)"\)', text))
    variables.update(re.findall(r"process\.env\.((?:PS2|BEVY_PS2)\w+)", text))
    variables.update(re.findall(r"\$\{((?:PS2|BEVY_PS2)[A-Z0-9_]+)[:}?-]", text))
for name in sorted(variables):
    if name not in settings:
        undocumented.append(f"docs/settings.md does not name the environment variable `{name}`")
for line in undocumented:
    print(line)

if "--web" in sys.argv:
    print("\n".join(sorted(web)))
for line in dead:
    print("dead link:", line)
if "--list" in sys.argv:
    print("Blender properties:", " ".join(sorted(properties)))
    print("features no example shows yet:", " ".join(unshown["features"]) or "none")
    print("properties no example shows yet:", " ".join(unshown["properties"]) or "none")
    print("properties of the rules library:", " ".join(sorted(rules_properties)))
    print("cargo features:", " ".join(sorted(features)))
    print("environment variables:", " ".join(sorted(variables)))
print(f"check-docs: {checked} links between files checked, {len(web)} web links not fetched, {len(dead)} dead; "
      f"{len(exported)} bevy_ps2 types and {len(rules_exported)} of the rules library, {len(missing)} not matched in the reference; "
      f"{len(examples)} examples, {len(properties)} Blender properties and {len(places['features'])} features with a section each, "
      f"{quoted} blocks of code quoted from the repository, {len(features)} cargo features and "
      f"{len(variables)} environment variables, {len(undocumented)} not documented")
sys.exit(1 if dead or missing or undocumented else 0)
