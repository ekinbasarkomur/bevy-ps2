#!/usr/bin/env python3
"""Checks this repository's Markdown documentation. Usage: tools/check-docs.py [--web] [--list]

Links: for every `[text](target)` and `![alt](target)` in every `.md` file, a relative
target must be a file or folder that exists, and a `#heading` part must be a heading of
the file it points into (as GitHub names headings). Links to the web are not fetched,
only listed with `--web`.

Reference: every type the `bevy_ps2` crate exports (the `pub use` lines and `pub struct`
in its lib.rs) must have a heading of its own in docs/reference.md.

Short pages: the three folders docs/examples/, docs/features/ and docs/properties/ hold
one short page per example, feature and property (tools/doc-page.py starts one).
- Every folder in examples/ must have docs/examples/<name>.md and be in a table of
  README.md's "Examples" section.
- Every custom property the loader (crates/bevy_ps2/src/scene.rs), a component made from
  a property (`impl FromProperty`) or the converter (tools/gltf2scene.py, tools/lod.py)
  reads by name must have docs/properties/<Name>.md and be named in docs/BLENDER.md.
- Every row of the table in README.md's "Features" section must link to a page in
  docs/features/.
- Every such page must have its kind's fixed sub-sections, in order (the lists are in
  tools/doc-page.py), a `Category:` line, and no `TODO` left by the scaffold. A property's
  "Shown by" and a feature's "Example program" must link to an example's page or say that
  there is none yet ("No example shows this yet." / "None yet.").
- Code these pages quote from the repository (a line "From `path`:" or "From `path`,
  lines 10-24:" above a code block, in any page of docs/) must still be in that file,
  line for line in order, and at those lines: `tools/doc-page.py quotes` writes moved
  line numbers again. A page with a "How it works" must quote some.
- The three indexes (docs/<folder>/README.md) and the examples' "Uses" lines must be in
  step with the pages: `tools/doc-page.py index` writes them.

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
for name in examples:
    if name not in in_tables:
        undocumented.append(f"README.md: the example `{name}` is in no table of the Examples section")
    if name not in doc_page.pages("examples"):
        undocumented.append(f"the example `{name}` has no page docs/examples/{name}.md (tools/doc-page.py example {name})")
for name in doc_page.pages("examples"):
    if name not in examples:
        undocumented.append(f"docs/examples/{name}.md is the page of an example that is not in examples/")
# Every custom property the loader, a component or the converter reads has a page, and is in the Blender guide.
properties = doc_page.properties_read()
blender = read("docs/BLENDER.md")
for name in sorted(properties):
    if name not in doc_page.pages("properties"):
        undocumented.append(f"the custom property `{name}` has no page docs/properties/{name}.md (tools/doc-page.py property {name})")
    if f"`{name}" not in blender:
        undocumented.append(f"docs/BLENDER.md does not name the custom property `{name}`")
# Every row of README's feature table links to a feature's page.
section = re.search(r"^## Features\n(.*?)^## ", read("README.md"), re.M | re.S)
rows = [line for line in (section.group(1) if section else "").splitlines() if line.startswith("|")][2:]
for line in rows:
    if not re.search(r"\]\(docs/features/[\w-]+\.md\)", line):
        undocumented.append(f"README.md: the row \"{line[2:60].strip()}...\" of the Features table links to no page of docs/features/ "
                            "(tools/doc-page.py feature <name>)")
# Each short page has its fixed sub-sections and says which example shows it.
unshown = {"features": [], "properties": []}
for kind, wanted in doc_page.SECTIONS.items():
    for name in doc_page.pages(kind):
        where, text = f"docs/{kind}/{name}.md", read("docs", kind, name + ".md")
        outside = "\n".join(line for line in text.split("```")[0::2])
        found = [heading for heading in re.findall(r"^## (.*?)\s*$", outside, re.M)]
        optional = doc_page.OPTIONAL[kind]
        if found != [heading for heading in wanted if heading in found] or any(h not in found for h in wanted if h not in optional):
            undocumented.append(f"{where}: its sub-sections must be, in this order: {' · '.join(wanted)} "
                                f"(missing: {', '.join(h for h in wanted if h not in found and h not in optional) or 'none'}; "
                                f"not expected or out of order: {', '.join(h for h in found if h not in wanted) or 'see the order'})")
        for heading in ("Try changing", "Ideas to change"):
            if heading in found and not re.search(r"^\|", doc_page.section(text, heading), re.M):
                undocumented.append(f"{where}: its \"{heading}\" has no table of changes and what each does")
        if "How it works" in found and not doc_page.quotes(text):
            undocumented.append(f"{where}: it quotes no code from the repository (a line \"From `examples/<name>/src/lib.rs`:\" above a code block)")
        if not doc_page.category(text):
            undocumented.append(f"{where}: no line `Category: [{doc_page.KINDS[kind][0]}](README.md) › <category>` under its title")
        if "TODO" in text:
            undocumented.append(f"{where}: {text.count('TODO')} TODO left to fill in")
        if kind in doc_page.NO_EXAMPLE:
            part = doc_page.section(text, "Shown by" if kind == "properties" else "Example program")
            if part.startswith(doc_page.NO_EXAMPLE[kind]):
                unshown[kind].append(name)
            elif not doc_page.linked(part, "examples"):
                undocumented.append(f"{where}: its \"{'Shown by' if kind == 'properties' else 'Example program'}\" links to no page of "
                                    f"docs/examples/ and does not begin \"{doc_page.NO_EXAMPLE[kind]}\"")
# Code quoted from the repository is still in the file it is quoted from.
quoted = 0
for path in sorted(doc_page.book_pages()):
    quoted += len(doc_page.quotes(read(path)))
    undocumented.extend(doc_page.check_quotes(path))
for path in doc_page.reindex(check=True):
    undocumented.append(f"{path} is not in step with the short pages: run tools/doc-page.py index")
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
    print("cargo features:", " ".join(sorted(features)))
    print("environment variables:", " ".join(sorted(variables)))
print(f"check-docs: {checked} links between files checked, {len(web)} web links not fetched, {len(dead)} dead; "
      f"{len(exported)} bevy_ps2 types, {len(missing)} not matched in the reference; "
      f"{len(examples)} examples, {len(properties)} Blender properties and {len(doc_page.pages('features'))} features with a page each, "
      f"{quoted} blocks of code quoted from the repository, {len(features)} cargo features and "
      f"{len(variables)} environment variables, {len(undocumented)} not documented")
sys.exit(1 if dead or missing or undocumented else 0)
