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

Examples: every folder in examples/ must be in a table of README.md's "Examples" section
and have a heading of its own in docs/examples.md.

Blender: every custom property the loader (crates/bevy_ps2/src/scene.rs), the converter
(tools/gltf2scene.py, tools/lod.py) or an engine component made from a property (an
`impl FromProperty` in crates/bevy_ps2/src/) reads by name must be named in
docs/BLENDER.md and listed in tools/engine-properties.json, the table the converter's
checks and the Blender add-on go by; and what that table lists of today's engine must be
in docs/BLENDER.md. The properties the rules library describes (crates/rules) must be
named in docs/BLENDER.md too, and must not be in the engine's table: they are the game's.

Settings: every cargo feature of a crate in crates/, and every environment variable the
build, the tools or a running game reads, must be named in docs/settings.md.

`--list` prints the properties, features and variables it found, to see what is checked.

Exit status 1 if a link is dead or any of these is missing.
"""
import glob, os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINK = re.compile(r"!?\[[^\]\n]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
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
        for target in LINK.findall(line):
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
# Every example is in README's tables and in the examples' index.
examples = sorted(name for name in os.listdir(os.path.join(ROOT, "examples"))
                  if os.path.isfile(os.path.join(ROOT, "examples", name, "Cargo.toml")))
section = re.search(r"^## Examples\n(.*?)^## ", read("README.md"), re.M | re.S)
in_tables = named("\n".join(line for line in (section.group(1) if section else "").splitlines() if line.startswith("|")))
indexed = set(re.findall(r"^### `([\w-]+)`", read("docs/examples.md"), re.M))
for name in examples:
    if name not in in_tables:
        undocumented.append(f"README.md: the example `{name}` is in no table of the Examples section")
    if name not in indexed:
        undocumented.append(f"docs/examples.md has no heading for the example `{name}`")
# Every custom property the loader or the converter reads is in the Blender guide.
loader = read("crates/bevy_ps2/src/scene.rs").split("\nmod tests")[0]      # its tests name properties of their own
properties = set(re.findall(r'(?:\.has|\.number|\.text|\bnumber|\bbits)\("([A-Z]\w*)"', loader))
properties.update(re.findall(r'\b(?:name|n|key) == "([A-Z]\w*)"', loader))
properties.update(re.findall(r'\("([A-Z]\w*)", Value::', loader))
converter = read("tools/gltf2scene.py")
properties.update(re.findall(r'extras\.get\("(\w+)"\)', converter))
properties.update(re.findall(r'startswith\("(Event\.)"\)', converter))
defaults = re.search(r"^DEFAULTS = \{(.*?)^\}", read("tools/lod.py"), re.M | re.S)
properties.update(re.findall(r'^    "(\w+)":', defaults.group(1) if defaults else "", re.M))
# So is every property an engine component reads when it is made from one (an
# `impl FromProperty`: the property's own value, and the others it looks at beside it).
for path in sorted(glob.glob(os.path.join(ROOT, "crates", "bevy_ps2", "src", "*.rs"))):
    source = open(path, encoding="utf-8").read().split("\nmod tests")[0]
    # (Written `impl FromProperty`, `impl crate::FromProperty` or with a type parameter;
    # `impl FromScene` is the same for a rule that waits for the object's whole scene.
    # The property's own name is in the sentence above the impl, as the line a game
    # writes: `app.property::<T>("Name")`.)
    for above, body in re.findall(r"((?:^///[^\n]*\n)*)^impl(?:<[^>\n]*>)? (?:crate::)?From(?:Property|Scene) for [\w<>]+ \{\n(.*?)^\}", source, re.M | re.S):
        properties.update(re.findall(r'"([A-Z]\w*)"', body))
        properties.update(re.findall(r'app\.property(?:_in_scene)?::<[^(\n]*>\("([A-Z]\w*)"\)', above))
    properties.update(re.findall(r'^(?:pub\(crate\) )?const \w+: \[&str; \d+\] = \[(.*?)\];', source, re.M | re.S) and
                      re.findall(r'"([A-Z]\w*)"', " ".join(re.findall(r'^(?:pub\(crate\) )?const \w+: \[&str; \d+\] = \[(.*?)\];', source, re.M | re.S))))
blender = read("docs/BLENDER.md")
for name in sorted(properties):
    if f"`{name}" not in blender:
        undocumented.append(f"docs/BLENDER.md does not name the custom property `{name}`")
# The one table the tools go by (the converter's checks, the Blender add-on) has every
# one of them too, and names nothing of today's engine that the guide leaves out.
import json
table = json.loads(read("tools/engine-properties.json"))
listed = {entry["name"]: entry for entry in table["properties"]}
patterns = tuple(pattern["pattern"].split("<")[0] for pattern in table.get("patterns", []))
for name in sorted(properties):
    if name not in listed and not (patterns and name.startswith(patterns)):
        undocumented.append(f"tools/engine-properties.json does not list the custom property `{name}`")
for name, entry in sorted(listed.items()):
    if not entry.get("arrives_with") and f"`{name}" not in blender:
        undocumented.append(f"docs/BLENDER.md does not name `{name}`, which tools/engine-properties.json lists")
# The rules library's properties are registered and described by the game that uses them:
# in the guide, and not in the engine's table.
rules_properties = set()
for path in sorted(glob.glob(os.path.join(ROOT, "crates", "rules", "src", "*.rs"))):
    source = open(path, encoding="utf-8").read().split("\nmod tests")[0]
    rules_properties.update(re.findall(r'\bField::\w+\(\s*"([A-Z]\w*)"', source))
    rules_properties.update(re.findall(r'\.property(?:_in_scene)?::<[^(\n]*>\("([A-Z]\w*)"\)', source))
for name in sorted(rules_properties):
    if f"`{name}" not in blender:
        undocumented.append(f"docs/BLENDER.md does not name the rules library's property `{name}`")
    if name in listed:
        undocumented.append(f"tools/engine-properties.json lists `{name}`, which is the rules library's")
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
    print("properties of the rules library:", " ".join(sorted(rules_properties)))
    print("cargo features:", " ".join(sorted(features)))
    print("environment variables:", " ".join(sorted(variables)))
print(f"check-docs: {checked} links between files checked, {len(web)} web links not fetched, {len(dead)} dead; "
      f"{len(exported)} bevy_ps2 types and {len(rules_exported)} of the rules library, {len(missing)} not matched in the reference; "
      f"{len(examples)} examples, {len(properties)} Blender properties, {len(features)} cargo features and "
      f"{len(variables)} environment variables, {len(undocumented)} not documented")
sys.exit(1 if dead or missing or undocumented else 0)
