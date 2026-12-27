#!/usr/bin/env python3
"""Makes this example's level: a long meadow and crates along it.

    assets/levels/LVL_Meadow.glb      the meadow, in pieces 64 m long, and the crates' places
    assets/collision/COL_Meadow.glb   what is walked on
    assets/props/PROP_Crate.glb       a crate
    assets/props/PROP_Barrel.glb      a barrel

The meadow runs from x = -32 to x = 608 along the world's x axis, 40 m wide, flat. Its
ground is ten objects of 64 m each ("Ground.000" to "Ground.009"): each is spawned and
despawned by itself, by its distance. Five crates (`PropSpawn = "Crate"`) stand along
it at x = 140, 240, 340, 440 and 540, 6 m to the side; the one at x = 340 has a
`SpawnRadius` of its own (30 m). A barrel (`PropSpawn = "Barrel"`) stands at x = 40, with
a `LoadRadius` of its own (200 m): the only object that places `PROP_Barrel`, so its
file is given back once the runner is that far from it.

Uses the small glTF writer of examples/fields/make-assets.py. Run from anywhere:
`python3 examples/streaming/make-assets.py`.
"""
import importlib.util, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("fields", os.path.join(HERE, "..", "fields", "make-assets.py"))
fields = importlib.util.module_from_spec(spec)
fields.__name__ = "fields_helpers"
# Only the helpers: the fields script makes its own world when run as a script.
source = open(spec.origin).read().split("\nfor tile in TILES:")[0]
exec(compile(source, spec.origin, "exec"), fields.__dict__)
fields.HERE = HERE
Glb, box, checker = fields.Glb, fields.box, fields.checker

PIECE, PIECES, WIDE = 64.0, 10, 20.0
CRATES = [140.0, 240.0, 340.0, 440.0, 540.0]
BARREL = 40.0


def ground_piece(x0):
    positions = [(x0, 0.0, -WIDE), (x0 + PIECE, 0.0, -WIDE), (x0, 0.0, WIDE), (x0 + PIECE, 0.0, WIDE)]
    return positions, [(0, 2, 1), (1, 2, 3)], [(0, 0), (8, 0), (0, 5), (8, 5)]


glb = Glb()
grass = glb.material("Grass", (1.0, 1.0, 1.0), checker(32, (80, 140, 60, 255), (100, 160, 75, 255)))
for k in range(PIECES):
    positions, triangles, uvs = ground_piece(-32.0 + PIECE * k)
    glb.node(f"Ground.{k:03}", glb.mesh(f"Ground.{k:03}", positions, triangles, grass, uvs))
for k, x in enumerate(CRATES):
    extras = {"PropSpawn": "Crate"}
    if x == 340.0:
        extras["SpawnRadius"] = 30.0
    glb.node(f"Crate.{k:03}", None, (x, 0.0, 6.0), extras)
glb.node("Barrel", None, (BARREL, 0.0, 6.0), {"PropSpawn": "Barrel", "LoadRadius": 200.0})
glb.write(os.path.join(HERE, "assets", "levels", "LVL_Meadow.glb"))

glb = Glb()
dirt = glb.material("Dirt", (0.5, 0.4, 0.3))
positions = [(-32.0, 0.0, -WIDE), (608.0, 0.0, -WIDE), (-32.0, 0.0, WIDE), (608.0, 0.0, WIDE)]
glb.node("Ground", glb.mesh("Ground", positions, [(0, 2, 1), (1, 2, 3)], dirt))
glb.write(os.path.join(HERE, "assets", "collision", "COL_Meadow.glb"))

glb = Glb()
wood = glb.material("Wood", (1.0, 1.0, 1.0), checker(16, (150, 100, 50, 255), (120, 80, 40, 255)))
positions, triangles = box((-0.6, 0.0, -0.6), (0.6, 1.2, 0.6))
glb.node("Crate", glb.mesh("Crate", positions, triangles, wood, [(p[0] + 0.6, p[1]) for p in positions]))
glb.write(os.path.join(HERE, "assets", "props", "PROP_Crate.glb"))

glb = Glb()
tin = glb.material("Tin", (0.3, 0.45, 0.6))
positions, triangles = box((-0.4, 0.0, -0.4), (0.4, 1.0, 0.4))
glb.node("Barrel", glb.mesh("Barrel", positions, triangles, tin))
glb.write(os.path.join(HERE, "assets", "props", "PROP_Barrel.glb"))
