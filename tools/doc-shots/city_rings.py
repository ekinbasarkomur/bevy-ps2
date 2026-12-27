#!/usr/bin/env python3
"""Draws docs/images/distances/rings.svg: the city of examples/city from above with the
three distances round the player where the example's tour starts.
Usage: tools/doc-shots/city_rings.py

The numbers are the example's (examples/city/src/lib.rs and make-city.py): tiles of
128 m, load radius 228 m, spawn radius 100 m, draw distance 80 m, fog from 40 m to 72 m.
"""
import math
import os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SCALE = 1.5  # pixels a metre
LEFT, TOP, WIDE, HIGH = -330.0, -240.0, 800.0, 560.0  # the part of the world shown, in metres
PLAYER = (0.0, 5.0)
TILE, LOAD, SPAWN, DRAW = 128.0, 228.0, 100.0, 80.0


def x(metres):
    return round((metres - LEFT) * SCALE, 1)


def y(metres):
    return round((metres - TOP) * SCALE, 1)


out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDE * SCALE:g}" height="{HIGH * SCALE:g}" viewBox="0 0 {WIDE * SCALE:g} {HIGH * SCALE:g}" font-family="sans-serif" font-size="15">',
       f'<rect width="{WIDE * SCALE:g}" height="{HIGH * SCALE:g}" fill="#ffffff"/>']
# The eight tiles: in memory if any of the tile is within the load radius.
for tx in range(4):
    for ty in range(2):
        mx, mz = tx * TILE, ty * TILE
        nearest = (max(mx - 64, min(PLAYER[0], mx + 64)), max(mz - 64, min(PLAYER[1], mz + 64)))
        loaded = ((nearest[0] - PLAYER[0]) ** 2 + (nearest[1] - PLAYER[1]) ** 2) ** 0.5 < LOAD
        out.append(f'<rect x="{x(mx - 64)}" y="{y(mz - 64)}" width="{TILE * SCALE:g}" height="{TILE * SCALE:g}" fill="{"#dfe9d8" if loaded else "#f1f1f1"}" stroke="#888" stroke-width="1.5"/>')
        for street in (-64.0, 0.0, 64.0):
            if loaded:
                out.append(f'<rect x="{x(mx - 64)}" y="{y(mz + street - 4) if abs(street) < 64 else y(mz + street - (4 if street > 0 else 0))}" width="{TILE * SCALE:g}" height="{(8 if abs(street) < 64 else 4) * SCALE:g}" fill="#b9b9b9"/>')
                out.append(f'<rect x="{x(mx + street - 4) if abs(street) < 64 else x(mx + street - (4 if street > 0 else 0))}" y="{y(mz - 64)}" width="{(8 if abs(street) < 64 else 4) * SCALE:g}" height="{TILE * SCALE:g}" fill="#b9b9b9"/>')
        out.append(f'<text x="{x(mx - 60)}" y="{y(mz + 58)}" fill="#555">City_{tx}x{ty}{"" if loaded else ": not in memory"}</text>')


def ring(centre, radius, colour, text, dash="", at=-0.6, width=2.5):
    dashes = f' stroke-dasharray="{dash}"' if dash else ""
    out.append(f'<circle cx="{x(centre[0])}" cy="{y(centre[1])}" r="{radius * SCALE:g}" fill="none" stroke="{colour}" stroke-width="{width}"{dashes}/>')
    if text:
        out.append(f'<text x="{x(centre[0] + math.cos(at) * radius) + 6}" y="{y(centre[1] + math.sin(at) * radius) - 6}" fill="{colour}" font-weight="bold">{text}</text>')


# The fog: a band from half the draw distance to nine tenths of it.
out.append(f'<circle cx="{x(PLAYER[0])}" cy="{y(PLAYER[1])}" r="{56 * SCALE:g}" fill="none" stroke="#9db4c8" stroke-opacity="0.45" stroke-width="{32 * SCALE:g}"/>')
for n, (radius, colour, text) in enumerate((
    (LOAD, "#7a4fb5", "Load radius, 228 m: inside it tiles and prop files are in memory"),
    (SPAWN, "#d2691e", "Spawn radius, 100 m: inside it an object is an entity"),
    (DRAW, "#1f6fbf", "Draw distance, 80 m: inside it an entity is drawn"),
)):
    ring(PLAYER, radius, colour, "")
    out.append(f'<rect x="14" y="{14 + n * 22}" width="22" height="4" fill="{colour}"/>')
    out.append(f'<text x="44" y="{22 + n * 22}" fill="{colour}" font-weight="bold">{text}</text>')
out.append(f'<rect x="14" y="76" width="22" height="10" fill="#9db4c8" fill-opacity="0.6"/>')
out.append('<text x="44" y="88" fill="#5d7890" font-weight="bold">Fog, from 40 m to 72 m: closed just before the draw distance</text>')
# The player, and four things with distances of their own.
out.append(f'<circle cx="{x(PLAYER[0])}" cy="{y(PLAYER[1])}" r="6" fill="#e0b000" stroke="#000"/>')
out.append(f'<text x="{x(PLAYER[0]) - 82}" y="{y(PLAYER[1]) + 5}">the player</text>')
for at, spawn, draw, colour in (
    ((48.0, 7.0), 40.0, 30.0, "#2e8b57"),
    ((80.0, 11.0), 90.0, 70.0, "#e07020"),
    ((160.0, 32.0), 120.0, 40.0, "#c03030"),
):
    ring(at, spawn, colour, "", dash="7 5", width=1.5)
    ring(at, draw, colour, "", width=1.5)
    out.append(f'<circle cx="{x(at[0])}" cy="{y(at[1])}" r="4" fill="{colour}"/>')
for n, (colour, text) in enumerate((
    ("#2e8b57", "A bin 48 m away: spawned within 40 m (dashed), drawn within 30 m. Not there yet."),
    ("#e07020", "The orange bin, 80 m away: its marker says 90 m and 70 m. There, and not drawn yet."),
    ("#c03030", "A car round its block: there within 120 m of the block's middle, drawn within 40 m of the camera."),
    ("#444444", "A building: spawned within 220 m and always drawn, in fewer triangles from 27 m and from 53 m."),
)):
    out.append(f'<rect x="14" y="{HIGH * SCALE - 96 + n * 22:g}" width="14" height="14" fill="{colour}"/>')
    out.append(f'<text x="36" y="{HIGH * SCALE - 84 + n * 22:g}">{text}</text>')
out.append("</svg>")
target = os.path.join(ROOT, "docs", "images", "distances", "rings.svg")
os.makedirs(os.path.dirname(target), exist_ok=True)
open(target, "w", encoding="utf-8").write("\n".join(out) + "\n")
print("city-rings:", target)
