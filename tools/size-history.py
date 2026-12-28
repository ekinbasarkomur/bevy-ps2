#!/usr/bin/env python3
"""Keeps the record of how large every example's console program was, version by version.

    tools/size-history.py add <version> <folder>   record the .elf files of a folder
    tools/size-history.py write                    write the tables of docs/program-sizes.md
    tools/size-history.py check                    fail if the page and the record disagree
    tools/size-history.py --self-test              check this tool itself

The record is tools/size-history.txt, plain text, a line for each size. A size is the RAM
the program takes once loaded, in bytes, as tools/elf-size.py counts it. Nothing here
fails because a program grew: that is tools/size-guard.py's work, for three programs.
This is for looking back: what grew, when, and by how much.

`add` takes a version like 0.13.0, or `develop` for what is not released yet. There is
one `develop` at most, always the last column: adding a release takes it out. Adding a
version again replaces its sizes. A program that is no example of this repository is left
out, with a note. Options:

    --how=ci        how the size is known: `ci`, measured from the program CI built (the
                    default); `built`, built again later from the version's tag;
                    `written`, a figure somebody wrote down at the time
    --date=<date>   the version's date, as 2026-12-20 (default: today)
    --label=<text>  the column's heading, if not the version

After `add`, run `write` and commit both files. CONTRIBUTING.md, "Versions and releases",
says when. The tables stand in the page between lines like `<!-- size-history: short -->`
and `<!-- /size-history -->`; everything outside them is written by hand.
"""
import datetime, glob, importlib.util, os, re, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
RECORD = os.path.join(HERE, "size-history.txt")
PAGE = os.path.join(ROOT, "docs", "program-sizes.md")
EXAMPLES = os.path.join(ROOT, "examples")
INDEX = os.path.join(ROOT, "docs", "examples", "README.md")

# The rows of the short table: from the smallest program to the largest games.
SHORT = ["hello", "quads", "sprites", "rally", "scene", "menu", "gleamway", "city", "thicket"]
# How a size is known, and the mark it has in the tables.
HOW = {"ci": "", "built": "*", "written": "†"}
SOURCE = {"ci": "measured from the programs CI built", "built": "built again from the tag",
          "written": "written down at the time"}
UNRELEASED = "develop"
HEADER = """\
# How large every example's console program was, version by version: bytes of RAM, as
# tools/elf-size.py counts them. Written by `tools/size-history.py add`; the tables of
# docs/program-sizes.md are made from it by `tools/size-history.py write`.
#
#   version <version> <date> [the column's heading]
#   first <example> <the first version that had the example>
#   <version> <example> <bytes> <how it is known: ci, built or written>
"""
BLOCK = re.compile(r"(<!-- size-history: ([\w-]+) -->\n)(.*?)(<!-- /size-history -->)", re.S)


def elf_size(path):
    spec = importlib.util.spec_from_file_location("elf_size", os.path.join(HERE, "elf-size.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.program_size(path)


def order(version):
    """Sorts versions by their numbers, and what is not released after them all."""
    if version == UNRELEASED:
        return (1, ())
    return (0, tuple(int(n) for n in version.split(".")))


class Record:
    def __init__(self, text=""):
        self.versions = {}      # version: (date, heading)
        self.first = {}         # example: version
        self.sizes = {}         # (version, example): (bytes, how)
        for number, line in enumerate(text.splitlines(), 1):
            words = line.split()
            if not words or line.startswith("#"):
                continue
            if words[0] == "version" and len(words) >= 3:
                self.versions[words[1]] = (words[2], " ".join(words[3:]))
            elif words[0] == "first" and len(words) == 3:
                self.first[words[1]] = words[2]
            elif len(words) == 4 and words[2].isdigit() and words[3] in HOW and words[0] in self.versions:
                if (words[0], words[1]) in self.sizes:
                    sys.exit(f"size-history: line {number} of the record: {words[1]} is there twice for {words[0]}")
                self.sizes[(words[0], words[1])] = (int(words[2]), words[3])
            else:
                sys.exit(f"size-history: line {number} of the record is not understood: {line}")

    def text(self):
        lines = [f"version {v} {self.versions[v][0]} {self.versions[v][1]}".rstrip() for v in self.columns()]
        lines += [f"first {name} {self.first[name]}" for name in sorted(self.first)]
        for version, name in sorted(self.sizes, key=lambda key: (order(key[0]), key[1])):
            size, how = self.sizes[(version, name)]
            lines.append(f"{version} {name} {size} {how}")
        return HEADER + "\n".join(lines) + "\n"

    def columns(self):
        return sorted(self.versions, key=order)

    def heading(self, version):
        return self.versions[version][1] or version

    def names(self):
        return sorted({name for _, name in self.sizes})

    def add(self, version, sizes, how="ci", date="", heading=""):
        """Puts in a version's sizes, {example: bytes}, in place of what it had."""
        if version != UNRELEASED:
            # Its programs are now those of a release: an example new in it is new in this one.
            self.versions.pop(UNRELEASED, None)
            self.sizes = {key: size for key, size in self.sizes.items() if key[0] != UNRELEASED}
            self.first = {n: version if v == UNRELEASED else v for n, v in self.first.items()}
        self.sizes = {key: size for key, size in self.sizes.items() if key[0] != version}
        self.versions[version] = (date, heading)
        for name, size in sizes.items():
            self.sizes[(version, name)] = (size, how)
            if name not in self.first or order(version) < order(self.first[name]):
                self.first[name] = version


# --- The tables -----------------------------------------------------------------------------


def kib(size):
    return f"{size / 1024:.0f}"


def signed(size):
    change = round(size / 1024)
    return "0" if change == 0 else f"{change:+d}".replace("-", "−")


def table(head, rows):
    lines = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    return "\n".join(lines + ["| " + " | ".join(row) + " |" for row in rows]) + "\n"


def links(index_text):
    """From the book's table of examples: {example: (its page as docs/program-sizes.md
    links to it, the heading it stands under)}."""
    found, heading = {}, ""
    for line in index_text.splitlines():
        if line.startswith("## "):
            heading = line[3:].strip()
        row = re.match(r"\| \[`([\w-]+)`\]\(([^)]+)\)", line)
        if row:
            found[row.group(1)] = (os.path.normpath(os.path.join("examples", row.group(2))).replace(os.sep, "/"), heading)
    return found


def has_plugin(name, examples=EXAMPLES):
    """Whether an example's console program is built on the engine's plugin: whether its
    Cargo.toml has bevy_ps2 under plain `[dependencies]`, which are those of every
    platform (an example that is gone: yes)."""
    path = os.path.join(examples, name, "Cargo.toml")
    if not os.path.exists(path):
        return True
    plain = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", read(path), re.M | re.S)
    return bool(plain and re.search(r"^bevy_ps2\b", plain.group(1), re.M))


def sizes_table(record, names, pages, changes, first):
    columns = record.columns()
    rows = []
    for name in names:
        row = [f"[`{name}`]({pages[name][0]})" if name in pages else f"`{name}`"]
        if first:
            row.append(record.heading(record.first[name]) if record.first[name] in record.versions else record.first[name])
        for i, version in enumerate(columns):
            size, how = record.sizes.get((version, name), (None, None))
            if size is None:
                row.append("")
                continue
            before = record.sizes.get((columns[i - 1], name)) if i else None
            row.append(kib(size) + HOW[how] + (f" ({signed(size - before[0])})" if changes and before else ""))
        rows.append(row)
    return table(["Example"] + (["First in"] if first else []) + [record.heading(v) for v in columns], rows)


def versions_table(record):
    rows = []
    for version in record.columns():
        how = [h for (v, _), (_, h) in record.sizes.items() if v == version]
        known = "; ".join(f"{SOURCE[h]}{f' ({HOW[h]})' if HOW[h] else ''}" + (f": {how.count(h)}" if len(set(how)) > 1 else "")
                          for h in HOW if h in how)
        rows.append([record.heading(version), record.versions[version][0], str(len(how)), known])
    return table(["Version", "Date", "Programs", "How the sizes are known"], rows)


def jumps_table(record):
    rows, columns = [], record.columns()
    for before, after in zip(columns, columns[1:]):
        changes = sorted((size - record.sizes[(before, name)][0], name)
                         for (version, name), (size, _) in record.sizes.items()
                         if version == after and (before, name) in record.sizes and has_plugin(name))
        if not changes:
            continue
        least, most = changes[0], changes[-1]
        rows.append([f"{record.heading(before)} → {record.heading(after)}", str(len(changes)),
                     signed(changes[len(changes) // 2][0]), f"`{least[1]}` {signed(least[0])}", f"`{most[1]}` {signed(most[0])}"])
    return table(["From → to", "Programs in both", "Middle change", "Lowest", "Highest"], rows)


def tables(record, index_text):
    """Every block the page can ask for: {its name: the text}."""
    pages = links(index_text)
    names = record.names()
    whole = [n for n in names if pages.get(n, ("", ""))[1] == "Small complete games"]
    bare = [n for n in names if not has_plugin(n)]
    others = [n for n in names if n not in whole and n not in bare]
    return {
        "short": sizes_table(record, [n for n in SHORT if n in names], pages, False, False),
        "versions": versions_table(record),
        "jumps": jumps_table(record),
        "no-plugin": sizes_table(record, bare, pages, True, True),
        "features": sizes_table(record, others, pages, True, True),
        "games": sizes_table(record, whole, pages, True, True),
    }


def render(page, blocks):
    """The page's text with every block written again."""
    seen = []

    def fill(match):
        name = match.group(2)
        if name not in blocks:
            sys.exit(f"size-history: the page asks for a table that does not exist: {name} (there are {', '.join(blocks)})")
        seen.append(name)
        return f"{match.group(1)}\n{blocks[name]}\n{match.group(4)}"

    page = BLOCK.sub(fill, page)
    missing = [name for name in blocks if name not in seen]
    if missing:
        sys.exit(f"size-history: the page has no place for: {', '.join(missing)}")
    return page


# --- Commands -------------------------------------------------------------------------------


def read(path):
    return open(path, encoding="utf-8").read()


def save(path, text):
    with open(path, "w", encoding="utf-8") as file:
        file.write(text)


def sizes_in(folder, known):
    """{example: bytes} of the .elf files in a folder, and the names that are no example."""
    sizes, strangers = {}, []
    for path in sorted(glob.glob(os.path.join(folder, "**", "*.elf"), recursive=True)):
        name = os.path.basename(path)[:-4]
        if name in known:
            sizes[name] = elf_size(path)
        else:
            strangers.append(name)
    return sizes, strangers


def add(args):
    options = dict(a[2:].split("=", 1) for a in args if a.startswith("--") and "=" in a)
    plain = [a for a in args if not a.startswith("--")]
    if len(plain) != 2 or len(plain) + len(options) != len(args) or set(options) - {"how", "date", "label"}:
        sys.exit(__doc__)
    version, folder = plain[0].removeprefix("v"), plain[1]
    how = options.get("how", "ci")
    date = options.get("date", datetime.date.today().isoformat())
    if version != UNRELEASED and not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit(f"size-history: a version is like 0.13.0, or {UNRELEASED}: not {version}")
    if how not in HOW:
        sys.exit(f"size-history: --how is one of {', '.join(HOW)}: not {how}")
    if not re.fullmatch(r"\d{4}-\d\d-\d\d", date):
        sys.exit(f"size-history: --date is like 2026-12-20: not {date}")
    record = Record(read(RECORD) if os.path.exists(RECORD) else "")
    sizes, strangers = sizes_in(folder, set(os.listdir(EXAMPLES)) | set(record.first))
    if strangers:
        print(f"size-history: left out, no examples of this repository: {', '.join(strangers)}")
    if not sizes:
        sys.exit(f"size-history: no example's .elf file in {folder}")
    record.add(version, sizes, how, date, options.get("label", ""))
    save(RECORD, record.text())
    print(f"size-history: recorded {len(sizes)} programs of {version}; now: tools/size-history.py write")


def write():
    save(PAGE, render(read(PAGE), tables(Record(read(RECORD)), read(INDEX))))
    print(f"size-history: wrote {os.path.relpath(PAGE, ROOT)}")


def check():
    record = Record(read(RECORD))
    page = read(PAGE)
    if record.text() != read(RECORD):
        sys.exit("size-history: tools/size-history.txt is not as the tool writes it (order or spaces)")
    if render(page, tables(record, read(INDEX))) != page:
        sys.exit("size-history: docs/program-sizes.md is not in step with tools/size-history.txt "
                 "(or an example's page moved): run tools/size-history.py write")
    print(f"size-history: {len(record.sizes)} sizes, {len(record.versions)} versions, the page is in step")


def self_test():
    import struct
    failed = []

    def expect(what, ok):
        print(f"  {'ok  ' if ok else 'FAIL'} {what}")
        if not ok:
            failed.append(what)

    print("size-history: self-test")
    record = Record()
    record.add("0.9.0", {"hello": 200 * 1024}, "built", "2026-01-01")
    record.add("0.10.0", {"hello": 210 * 1024, "quads": 1000 * 1024}, "ci", "2026-01-02")
    record.add("develop", {"hello": 205 * 1024, "quads": 1000 * 1024 + 100, "new": 5000}, "ci", "2026-01-03", "0.11 soon")
    expect("0.10 comes after 0.9, what is not released comes last", record.columns() == ["0.9.0", "0.10.0", "develop"])
    expect("the record reads back as it was written", Record(record.text()).text() == record.text())
    expect("an example's first version is the first that has it",
           record.first == {"hello": "0.9.0", "quads": "0.10.0", "new": "develop"})
    lines = sizes_table(record, ["hello", "quads"], {"hello": ("a.md#hello", "")}, True, False).splitlines()
    expect("a column for each version, with its heading", lines[0] == "| Example | 0.9.0 | 0.10.0 | 0.11 soon |")
    expect("each size with its change, its mark and its link", lines[2] == "| [`hello`](a.md#hello) | 200* | 210 (+10) | 205 (−5) |")
    expect("an empty cell where nothing is known, and no sign on no change", lines[3] == "| `quads` |  | 1000 | 1000 (0) |")
    expect("links are led from docs/examples/ to docs/",
           links("## Games\n| [`a`](a.md) | x |\n| [`b`](../2d/b.md#the-b-example) | x |")
           == {"a": ("examples/a.md", "Games"), "b": ("2d/b.md#the-b-example", "Games")})
    record.add("0.11.0", {"hello": 204 * 1024, "new": 6000}, "ci", "2026-01-04")
    expect("a release takes the place of what was not released",
           record.columns() == ["0.9.0", "0.10.0", "0.11.0"] and record.first["new"] == "0.11.0"
           and not any(v == "develop" for v, _ in record.sizes))
    record.add("0.11.0", {"hello": 203 * 1024}, "ci", "2026-01-04")
    expect("a version added again is replaced whole", ("0.11.0", "new") not in record.sizes)
    page = "before\n<!-- size-history: t -->\nold\n<!-- /size-history -->\nafter\n"
    once = render(page, {"t": "| new |\n"})
    expect("only what is between the marks is written", once.startswith("before\n") and once.endswith("\nafter\n") and "old" not in once)
    expect("writing twice changes nothing", render(once, {"t": "| new |\n"}) == once)
    folder = tempfile.mkdtemp()
    try:
        # Two segments: one loaded (type 1), one not (type 4).
        elf = bytearray(52 + 64)
        struct.pack_into("<I", elf, 0x1C, 52)
        struct.pack_into("<HH", elf, 0x2A, 32, 2)
        struct.pack_into("<6I", elf, 52, 1, 0, 0, 0, 10, 4096)
        struct.pack_into("<6I", elf, 84, 4, 0, 0, 0, 10, 999)
        for name, text in (("a", "[dependencies]\nbevy_ps2 = 1\n"), ("b", "[dependencies]\nps2-rt = 1\n[target.x.dependencies]\nbevy_ps2 = 1\n")):
            os.mkdir(os.path.join(folder, name))
            save(os.path.join(folder, name, "Cargo.toml"), text)
        expect("an example that needs the plugin's crate only off the console counts as without it",
               has_plugin("a", folder) and not has_plugin("b", folder))
        for name in ("hello", "stranger"):
            open(os.path.join(folder, name + ".elf"), "wb").write(elf)
        expect("a folder's programs are measured as elf-size does, strangers left out",
               sizes_in(folder, {"hello"}) == ({"hello": 4096}, ["stranger"]))
    finally:
        shutil.rmtree(folder, ignore_errors=True)
    if failed:
        sys.exit(f"size-history: self-test failed: {'; '.join(failed)}")


if __name__ == "__main__":
    args = sys.argv[1:]
    if args[:1] == ["add"]:
        add(args[1:])
    elif args == ["write"]:
        write()
    elif args == ["check"]:
        check()
    elif args == ["--self-test"]:
        self_test()
    else:
        sys.exit(__doc__)
