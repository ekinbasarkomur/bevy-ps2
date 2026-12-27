#!/usr/bin/env python3
"""The list of properties and kinds a game knows (`assets/properties.json`): making it,
reading it, and checking a Blender object's custom properties against it.

    tools/props.py merge <game.json> <out.json> --game=<name>   make the list file
    tools/props.py --self-test                                  check this file's own rules

The list has two halves. The engine's and the converter's own properties are one table,
tools/engine-properties.json. A game's kinds, their fields and the properties it has
described come from its Rust code: a PC build with the `describe` feature of bevy_ps2
writes them out (crates/bevy_ps2/src/describe.rs), which is what `./x props <game>` and
every `./x` build run. `merge` joins the two. The file is written only when its content
has changed, so its date says when the list last changed.

Rust and the table are where properties are declared; the list file is only how the
tools get to know them, and Blender only holds values. Nothing here writes Rust.

This module is also what checks values, for the converter (tools/gltf2scene.py) and
for the Blender add-on (tools/blender/bevy_ps2_props, which carries a copy), so both
say the same about the same object. It uses nothing outside Python's standard library.

docs/workflow/checks.md describes the file and the checks.
"""
import difflib, json, math, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ENGINE_TABLE = os.path.join(HERE, "engine-properties.json")
# What a collection's prefix is, for names that arrive with it and are stored without.
PREFIXES = {"prop": ("PROP_",), "character": ("CH_",), "level": ("LVL_",), "scene": ()}
NUMBER_TYPES = ("number", "whole", "angle")
VECTOR_SIZE = {"vector2": (2,), "vector3": (3,), "direction": (3,), "color": (3, 4), "color_alpha": (4, 3)}
TEXT_TYPES = ("text", "multiline", "object", "mesh", "asset")


# -- Making the file -------------------------------------------------------------------
def merge(game, engine, name):
    """The list file's content: the engine's table and one game's registrations."""
    kind_property = game.get("kind_property") or engine.get("kind_property", "Kind")
    registered = set(game.get("registered", []))
    kinds = sorted(game.get("kinds", []), key=lambda kind: kind["name"])
    properties, seen = [], set()
    own = registered | {entry["name"] for entry in game.get("properties", [])}
    for entry in engine["properties"]:
        # A property that is not in the engine yet gives way to a game's own of the
        # same name.
        if entry.get("arrives_with") and entry["name"] in own:
            continue
        entry = dict(entry, **{"from": "engine"})
        if entry["name"] == "Kind":
            entry["name"] = kind_property
        if entry.get("reads") == "game":
            # Read only by a game that registers it: whether this one does.
            entry["registered"] = entry["name"] in registered or (entry["name"] == kind_property and bool(kinds))
        properties.append(entry)
        seen.add(entry["name"])
    for entry in sorted(game.get("properties", []), key=lambda field: field["name"]):
        if entry["name"] in seen:
            continue  # the engine's own description stands
        properties.append(dict(entry, **{"from": "game", "registered": True}))
        seen.add(entry["name"])
    # A rule without a description: known by name, so it is no typing mistake.
    for rule in sorted(registered - seen):
        properties.append({"name": rule, "type": "any", "about": "", "group": "", "from": "game", "registered": True})
    out = {"format": 1, "game": name, "kind_property": kind_property, "kinds": kinds, "properties": properties,
           "settings": dict(sorted(game.get("settings", {}).items()))}
    for key in ("patterns", "names", "export", "material_notes"):
        out[key] = engine.get(key, [])
    return out


def write_if_changed(path, content):
    """Writes the list file unless it already says the same. True if it was written."""
    text = json.dumps(content, indent=1, ensure_ascii=False) + "\n"
    if os.path.isfile(path) and open(path, encoding="utf-8").read() == text:
        return False
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, "w", encoding="utf-8") as out:
        out.write(text)
    return True


# -- Reading it ------------------------------------------------------------------------
class Table:
    """A list file, ready to look names up in."""

    def __init__(self, content):
        self.content = content
        self.game = content.get("game", "")
        self.kind_property = content.get("kind_property", "Kind")
        self.kinds = {kind["name"]: kind for kind in content.get("kinds", [])}
        self.properties = {entry["name"]: entry for entry in content.get("properties", [])}
        self.patterns = content.get("patterns", [])
        # The game-wide values: what a field is when neither the object nor its prop says.
        self.settings = content.get("settings", {})
        # Every field of every kind, by name (the first kind that has it).
        self.fields = {}
        for kind in content.get("kinds", []):
            for field in kind.get("fields", []):
                self.fields.setdefault(field["name"], field)
        # Old names, and what each is called now.
        self.renamed = {}
        for entry in list(self.properties.values()) + list(self.fields.values()):
            for old in entry.get("renamed_from", []):
                self.renamed[old] = entry["name"]

    @staticmethod
    def load(path):
        with open(path, encoding="utf-8") as file:
            return Table(json.load(file))

    def entry(self, name, kind=None):
        """What is known about the property `name`, on an object of the kind `kind`."""
        if kind in self.kinds:
            for field in self.kinds[kind].get("fields", []):
                if field["name"] == name:
                    return field
        return self.properties.get(name) or self.fields.get(name)

    def old_name(self, name, has):
        """Whether `name`, on an object that has the properties `has`, is the old name
        of a renamed property. A name the engine also knows, as what belongs beside
        another property (`WalkSpeed` beside `MoveIntent`), is the old name only on an
        object without that other property."""
        if name not in self.renamed:
            return False
        known = self.properties.get(name)
        if known is None:
            return True
        beside = known.get("companion_of") or []
        beside = [beside] if isinstance(beside, str) else beside
        return bool(beside) and not any(main in has for main in beside)

    def is_pattern(self, name):
        return name.startswith("Event.") and name.count(".") >= 2

    def names(self):
        return sorted(set(self.properties) | set(self.fields))

    def suggest(self, name):
        """The name `name` was probably meant to be: what it was renamed to, or the
        closest known name. None if nothing is close."""
        if name in self.renamed:
            return self.renamed[name]
        # A game that calls the kind's property something else: `Kind` meant that.
        if name == "Kind" and self.kind_property != "Kind":
            return self.kind_property
        lowered = {known.lower(): known for known in self.names()}
        if name.lower() in lowered:
            return lowered[name.lower()]
        close = difflib.get_close_matches(name, self.names(), n=1, cutoff=0.7)
        return close[0] if close else None


# -- Values ----------------------------------------------------------------------------
def plain(value):
    """A custom property's value as the checks see it: a property written as a small
    table with one entry counts as that entry's value, and a pointer to something in
    the Blender file (an object, a collection, a picture) as its name."""
    if isinstance(value, dict):
        if set(value) == {"name", "type"} and isinstance(value["name"], str):
            return value["name"]
        if len(value) == 1:
            return next(iter(value.values()))
    return value


def is_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def numbers_of(value):
    """The numbers of a vector or colour: a list of them, or text with them in it."""
    if isinstance(value, (list, tuple)):
        return list(value) if all(is_number(v) for v in value) else None
    if isinstance(value, str):
        try:
            return [float(part) for part in value.replace(",", " ").split()]
        except ValueError:
            return None
    return None


def list_of(value):
    """The parts of a list of texts: a list, or text with commas between."""
    if isinstance(value, (list, tuple)):
        return [plain(part) for part in value]
    if isinstance(value, str):
        return [part.strip() for part in value.split(",") if part.strip()]
    return None


def number_text(value):
    """A number as the scene file's text keeps it: no exponent, no needless digits."""
    text = f"{float(value):.6f}".rstrip("0").rstrip(".")
    return "0" if text in ("", "-0") else text


def stored(name, value, entry):
    """What goes into the scene file for a property: a number, text, or None for a
    value the file cannot hold. `entry` is what the list knows of it (None: nothing).
    The rules are in crates/bevy_ps2/src/fields.rs."""
    value = plain(value)
    kind = (entry or {}).get("type", "")
    if isinstance(value, bool):
        return 1.0 if value else 0.0
    if is_number(value):
        return float(value)
    if isinstance(value, (list, tuple)):
        if value and all(is_number(v) and not isinstance(v, bool) for v in value):
            numbers = [float(v) for v in value]
            if kind in ("vector3", "direction") and len(numbers) == 3:
                # Blender's axes (z up) to the game's (y up), as the exporter does
                # for places.
                x, y, z = numbers
                numbers = [x, z, -y]
            return " ".join(number_text(v) for v in numbers)
        parts = [plain(part) for part in value]
        if parts and all(isinstance(part, str) for part in parts):
            return ", ".join(strip_prefix(part, entry, name) for part in parts)
        return None
    if isinstance(value, str):
        return strip_prefix(value, entry, name)
    return None


def strip_prefix(text, entry, name):
    """A prop, character or level is named without its collection's prefix."""
    asset = (entry or {}).get("asset")
    if entry is None:
        asset = {"PropSpawn": "prop", "LevelExit": "level"}.get(name)
    for prefix in PREFIXES.get(asset, ()):
        if text.startswith(prefix):
            return text[len(prefix) :]
    return text


class Problem:
    """Something wrong with one property of one object."""

    def __init__(self, level, name, message, suggestion=None):
        self.level, self.name, self.message, self.suggestion = level, name, message, suggestion

    def __repr__(self):
        return f"{self.level}: {self.message}"


def check_value(name, value, entry, table):
    """What is wrong with `value` for the property `entry` describes: a list of
    (level, message), empty when it is fine."""
    kind = entry.get("type", "any")
    value = plain(value)
    out = []
    warn = lambda message: out.append(("warning", message))
    if kind in ("any", "marker") or entry.get("marker"):
        return out
    if "any_value" in entry and not isinstance(value, str):
        return out
    if entry.get("array") and isinstance(value, (list, tuple)):
        values = list(value)
    elif entry.get("list") and kind in TEXT_TYPES:
        values = list_of(value)
        if values is None or not all(isinstance(v, str) for v in values):
            warn(f"'{name}' should be text: names with commas between")
            return out
    else:
        values = [value]
    low, high = entry.get("min"), entry.get("max")
    if kind == "angle":
        low, high = (None if v is None else math.radians(v) for v in (low, high))
    for one in values:
        if kind in NUMBER_TYPES:
            if not is_number(one):
                warn(f"'{name}' should be a number, and is {describe(one)}")
                break
            if kind == "whole" and float(one) != int(one):
                warn(f"'{name}' should be a whole number, and is {one:g}")
            shown = math.degrees(one) if kind == "angle" else one
            if low is not None and one < low - 1e-6 or high is not None and one > high + 1e-6:
                # An entry may have one end only: a radius has a smallest and no largest.
                least, most = entry.get("min"), entry.get("max")
                if most is None:
                    warn(f"'{name}' is {shown:g}, below {least:g}")
                elif least is None:
                    warn(f"'{name}' is {shown:g}, above {most:g}")
                else:
                    warn(f"'{name}' is {shown:g}, outside {least:g} to {most:g}")
            if entry.get("power_of_two") and one and (int(one) & (int(one) - 1) or one != int(one)):
                warn(f"'{name}' is {one:g}, which is not a power of two")
        elif kind == "switch":
            if not (isinstance(one, bool) or one in (0, 1)):
                warn(f"'{name}' should be on or off, and is {describe(one)}")
        elif kind == "choice":
            choices = entry.get("choices", [])
            if not isinstance(one, str):
                warn(f"'{name}' should be one of {', '.join(choices)}, and is {describe(one)}")
            elif one.lower() not in [choice.lower() for choice in choices]:
                close = difflib.get_close_matches(one, choices, n=1, cutoff=0.5)
                hint = f" (did you mean '{close[0]}'?)" if close else ""
                warn(f"'{name}' is '{one}', which is not one of {', '.join(choices)}{hint}")
        elif kind == "flags":
            count = len(entry.get("choices", []))
            if not is_number(one) or one != int(one) or one < 0:
                warn(f"'{name}' should be a whole number of bits, and is {describe(one)}")
            elif count and int(one) >= 1 << count:
                warn(f"'{name}' is {int(one)}, which has bits beyond its {count} names")
        elif kind in VECTOR_SIZE:
            numbers = numbers_of(one)
            sizes = VECTOR_SIZE[kind]
            if numbers is None or len(numbers) not in sizes:
                warn(f"'{name}' should be {sizes[0]} numbers, and is {describe(one)}")
            elif kind.startswith("color") and any(v < -1e-6 or v > 1 + 1e-6 for v in numbers):
                warn(f"'{name}' is a colour: its numbers go from 0 to 1")
        elif kind in TEXT_TYPES:
            if not isinstance(one, str):
                warn(f"'{name}' should be text, and is {describe(one)}")
            elif entry.get("asset") == "kind" and one and one not in table.kinds:
                close = difflib.get_close_matches(one, list(table.kinds), n=1, cutoff=0.5)
                hint = f" (did you mean '{close[0]}'?)" if close else ""
                out.append(("error", f"'{name}' is '{one}', and the game has no kind called that{hint}"))
    if entry.get("rising") and len(values) > 1 and all(is_number(v) for v in values):
        if any(b <= a for a, b in zip(values, values[1:])):
            warn(f"'{name}' should rise: each distance further than the one before")
    return out


def describe(value):
    if isinstance(value, bool):
        return "on" if value else "off"
    if isinstance(value, str):
        return f"the text '{value}'"
    if isinstance(value, (list, tuple)):
        return f"a list of {len(value)}"
    if is_number(value):
        return f"{value:g}"
    return "something else"


def check_object(extras, table, objects=None):
    """Every problem with one object's custom properties, as a list of `Problem`.
    `objects`, if given, is the names of the objects of the same file: a reference to
    another object is then checked to name one of them."""
    out = []
    if not isinstance(extras, dict):
        return out
    kind = plain(extras.get(table.kind_property))
    kind = kind if isinstance(kind, str) else None
    for name, value in extras.items():
        # (`InstanceOf` is the tools' own note on a collection instance, known even to
        # a list written before it was.)
        if table.is_pattern(name) or name == "InstanceOf":
            continue
        old = table.old_name(name, extras)
        entry = None if old else table.entry(name, kind)
        if entry is None:
            suggestion = table.suggest(name)
            if old:
                message = f"'{name}' is now called '{suggestion}'"
            elif suggestion:
                message = f"'{name}' is not a property the game knows (did you mean '{suggestion}'?)"
            else:
                message = f"'{name}' is not a property the game knows"
            out.append(Problem("warning", name, message, suggestion))
            continue
        for level, message in check_value(name, value, entry, table):
            out.append(Problem(level, name, message))
        if objects is not None and entry.get("type") in ("object", "mesh"):
            # (A copy's marker may name objects of its own level, which is this file.)
            for target in list_of(plain(value)) or []:
                if isinstance(target, str) and target and target not in objects:
                    out.append(Problem("warning", name, f"'{name}' names '{target}', and there is no object called that in this file"))
    # The levels of detail: lists no longer than the number of levels.
    levels = plain(extras.get("LodLevels"))
    if is_number(levels):
        for name in ("LodTriangles", "LodTextures", "LodColours", "LodDistances"):
            value = extras.get(name)
            if isinstance(value, (list, tuple)) and len(value) > int(levels):
                out.append(Problem("warning", name, f"'{name}' has {len(value)} entries for {int(levels)} levels: the last {len(value) - int(levels)} are not used"))
    return out


# -- The self-test -----------------------------------------------------------------------
def self_test():
    engine = json.load(open(ENGINE_TABLE, encoding="utf-8"))
    game = {
        "kind_property": "Kind",
        "kinds": [
            {"name": "Lamp", "about": "", "group": "", "fields": [
                {"name": "Brightness", "type": "number", "default": 1, "about": "", "group": "", "min": 0, "max": 4},
                {"name": "Tint", "type": "color", "default": [1, 1, 1], "about": "", "group": ""},
                {"name": "Beam", "type": "angle", "default": 90, "about": "", "group": "", "min": 0, "max": 180},
            ]},
            {"name": "Guard", "about": "", "group": "", "fields": [
                {"name": "Speed", "type": "number", "default": 2, "about": "", "group": "", "renamed_from": ["WalkSpeed"]},
                {"name": "Round", "type": "object", "default": "", "about": "", "group": "", "list": True},
                {"name": "Mood", "type": "choice", "default": "calm", "choices": ["calm", "alert"], "about": "", "group": ""},
                {"name": "Side", "type": "flags", "default": 1, "choices": ["red", "blue"], "about": "", "group": ""},
                {"name": "Heading", "type": "direction", "default": [0, 0, -1], "about": "", "group": ""},
            ]},
        ],
        "properties": [{"name": "Points", "type": "whole", "default": 10, "about": "", "group": "", "min": 0, "max": 100}],
        "registered": ["Points", "Spawner", "Waypoint"],
    }
    content = merge(game, engine, "test")
    table = Table(content)
    failed = []

    def check(what, ok):
        if not ok:
            failed.append(what)

    # The file: engine entries first and in the table's order, the game's after.
    names = [entry["name"] for entry in content["properties"]]
    check("engine entries come first", names[0] == "SpawnPoint" and names[-2:] == ["Points", "Waypoint"])
    check("kinds are sorted", [kind["name"] for kind in content["kinds"]] == ["Guard", "Lamp"])
    check("a registered engine property says so", table.properties["Spawner"]["registered"] and not table.properties["LevelExit"]["registered"])
    check("the Kind property is registered when there are kinds", table.properties["Kind"]["registered"])
    check("a rule without a description is known", table.properties["Waypoint"]["type"] == "any")
    check("the same content is not written twice", _twice(content))
    # (No entry of the engine's table is waiting for a branch now: mark one here.)
    waiting = json.loads(json.dumps(engine))
    next(entry for entry in waiting["properties"] if entry["name"] == "Hurtbox")["arrives_with"] = "a branch"
    own_name = merge(dict(game, registered=["Hurtbox"]), waiting, "test")
    check("a game's own name wins over one that is not in the engine yet", Table(own_name).properties["Hurtbox"]["from"] == "game")
    other = merge(dict(game, kind_property="Type"), engine, "test")
    check("the kind property can have another name", "Type" in Table(other).properties and "Kind" not in Table(other).properties)

    def problems(extras, objects=None):
        return [(p.level, p.name) for p in check_object(extras, table, objects)]

    def message(extras):
        return " | ".join(p.message for p in check_object(extras, table))

    check("a right object has no problems", problems({"Kind": "Guard", "Speed": 3.5, "Round": "A, B", "Mood": "alert", "Side": 3, "Points": 5, "Trigger": 1, "Layers": 2, "NoFog": 0, "Event.Walk.Step": [0.2], "Waypoint": "x"}, {"A", "B"}) == [])
    check("an unknown name", problems({"Brightnes": 2}) == [("warning", "Brightnes")] and "did you mean 'Brightness'" in message({"Brightnes": 2}))
    check("a name in other capitals", "did you mean 'Points'" in message({"points": 2}))
    check("a renamed name", "now called 'Speed'" in message({"WalkSpeed": 2}))
    check("an old name the engine also knows is the engine's beside its own property", message({"MoveIntent": 1, "WalkSpeed": 2}) == "")
    check("nothing close", "did you mean" not in message({"Zzzzqq": 2}))
    check("a wrong type", "should be a number" in message({"Speed": "fast"}) and "should be text" in message({"PropSpawn": 3}))
    check("out of range", "outside 0 to 4" in message({"Brightness": 9}) and "outside 0 to 100" in message({"Points": -1}))
    check("a range with one end", "is -1, below 0" in message({"Radius": -1}) and message({"Radius": 100}) == "")
    check("an angle's range is in degrees", message({"Beam": math.radians(90)}) == "" and "outside 0 to 180" in message({"Beam": math.radians(200)}))
    check("not whole", "whole number" in message({"Points": 2.5}))
    check("a choice", "not one of calm, alert" in message({"Mood": "angry"}) and "did you mean 'alert'" in message({"Mood": "alerts"}))
    check("Blend in capitals", message({"Blend": "ADD"}) == "")
    check("flags", "bits beyond" in message({"Side": 4}) and message({"Side": 3}) == "")
    check("a colour", message({"Tint": [1, 0.5, 0]}) == "" and "3 numbers" in message({"Tint": [1, 0]}) and "0 to 1" in message({"Tint": [2, 0, 0]}))
    check("an unknown kind is an error", problems({"Kind": "Gaurd"}) == [("error", "Kind")] and "did you mean 'Guard'" in message({"Kind": "Gaurd"}))
    check("a spawner of an unknown kind", problems({"Spawner": "Ghost"}) == [("error", "Spawner")])
    check("a reference to nothing", problems({"Kind": "Guard", "Round": "A, C"}, {"A", "B"}) == [("warning", "Round")])
    check("a pointer counts as its name", problems({"Kind": "Guard", "Round": [{"name": "A", "type": "Object"}]}, {"A"}) == [])
    check("the levels of detail", "should rise" in message({"LodLevels": 2, "LodDistances": [20, 10]}) and "not a power of two" in message({"LodTopTexture": 100}) and "are not used" in message({"LodLevels": 1, "LodTriangles": [0.5, 0.2]}))
    check("a field of the object's own kind wins", table.entry("Speed", "Guard")["type"] == "number")

    # What the scene file gets.
    check("a switch", stored("A", True, None) == 1.0 and stored("A", False, None) == 0.0)
    check("a number", stored("A", 3, None) == 3.0)
    check("a vector turns to the game's axes", stored("Heading", [1, 2, 3], table.entry("Heading")) == "1 3 -2")
    check("a colour stays", stored("Tint", [1, 0.5, 0.25], table.entry("Tint")) == "1 0.5 0.25")
    check("numbers without a type", stored("X", [0.1, 2], None) == "0.1 2")
    check("a list of names", stored("Round", ["A", {"name": "B", "type": "Object"}], table.entry("Round")) == "A, B")
    check("a pointer", stored("Round", {"name": "A", "type": "Object"}, table.entry("Round")) == "A")
    check("a prop's prefix goes", stored("PropSpawn", {"name": "PROP_Lamp", "type": "Collection"}, table.entry("PropSpawn")) == "Lamp" and stored("PropSpawn", "PROP_Lamp", None) == "Lamp" and stored("LevelExit", "LVL_Yard", table.entry("LevelExit")) == "Yard")
    check("a model keeps its prefix", stored("Model", "CH_Guard", table.entry("Model")) == "CH_Guard")
    check("a table of one counts as its value", stored("Rotate", {"speed": 2}, None) == 2.0)
    check("what cannot be kept", stored("X", {"a": 1, "b": 2}, None) is None and stored("X", [], None) is None)

    example_checks(check)
    print(f"props self-test: {'ok' if not failed else 'FAILED: ' + '; '.join(failed)}")
    return 1 if failed else 0


def example_checks(check):
    """The converter on examples/workflow: the yard is clean, and every mistake planted
    in LVL_Wrong is caught. Skipped where the example is not there (a game's own copy
    of the tools)."""
    import contextlib, io, tempfile

    example = os.path.join(os.path.dirname(HERE), "examples", "workflow", "assets")
    if not os.path.isfile(os.path.join(example, "properties.json")):
        return
    sys.path.insert(0, HERE)
    import gltf2scene

    def convert(level, **options):
        out = io.StringIO()
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(out):
            options["properties"] = os.path.join(example, "properties.json")
            try:
                gltf2scene.convert(os.path.join(example, "levels", level + ".glb"), folder, prefix="levels/", options=options)
            except SystemExit as stopped:
                return out.getvalue(), str(stopped)
        return out.getvalue(), None

    said, stopped = convert("LVL_Yard")
    check("the example's yard has no warnings", stopped is None and "warning" not in said and "ERROR" not in said)
    # (The file has 21 objects and 12 meshes: the two copies' three objects each and
    # the lamp's two meshes go.)
    check("the copies under its collection instances are left out", "15 objects, 10 meshes" in said)
    said, stopped = convert("LVL_Wrong", **{"unknown-kind": "warn"})
    for caught in (
        "object 'Ghost': 'Kind' is 'Gost', and the game has no kind called that",
        "object 'Lamp.Typo': 'Brightnes' is not a property the game knows (did you mean 'Brightness'?)",
        "object 'Lamp.Far': 'Brightness' is 9, outside 0 to 4",
        "object 'Crate.Odd': 'Weight' should be a number, and is the text 'heavy'",
        "object 'Old': 'WalkSpeed' is now called 'Speed'",
    ):
        check(f"the converter catches: {caught}", f"warning: LVL_Wrong: {caught}" in said)
    check("with unknown_kind = warn the build goes on", stopped is None)
    said, stopped = convert("LVL_Wrong")
    check("an unknown kind stops the build otherwise", stopped is not None and "a kind the game does not have" in stopped and "ERROR: LVL_Wrong: object 'Ghost'" in said)


def _twice(content):
    import tempfile

    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "assets", "properties.json")
        return write_if_changed(path, content) and not write_if_changed(path, content)


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    options = dict(a[2:].split("=", 1) for a in sys.argv[1:] if a.startswith("--") and "=" in a)
    if len(args) != 3 or args[0] != "merge":
        sys.exit(__doc__)
    game = json.load(open(args[1], encoding="utf-8")) if os.path.isfile(args[1]) else {}
    engine = json.load(open(ENGINE_TABLE, encoding="utf-8"))
    content = merge(game, engine, options.get("game", ""))
    changed = write_if_changed(args[2], content)
    kinds, own = len(content["kinds"]), sum(1 for e in content["properties"] if e["from"] == "game")
    print(f"props: {args[2]}: {kinds} kinds, {own} properties of the game's, {len(content['properties']) - own} of the engine's" + ("" if changed else " (unchanged)"))
