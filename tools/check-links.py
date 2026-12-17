#!/usr/bin/env python3
"""Checks the links between this repository's Markdown files. Usage: tools/check-links.py

For every `[text](target)` and `![alt](target)` in every tracked `.md` file: a relative
target must be a file or folder that exists, and a `#heading` part must be a heading of
the file it points into (as GitHub names headings). Links to the web are not fetched,
only listed with `--web`. Exit status 1 if any link is dead.
"""
import os, re, subprocess, sys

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
if "--web" in sys.argv:
    print("\n".join(sorted(web)))
for line in dead:
    print("dead link:", line)
print(f"check-links: {checked} links between files checked, {len(web)} web links not fetched, {len(dead)} dead")
sys.exit(1 if dead else 0)
