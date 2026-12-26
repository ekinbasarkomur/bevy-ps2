#!/usr/bin/env python3
"""Makes this example's level and its tower in four versions.

    assets/levels/LVL_Lookout.glb          a flat field and the tower's place
    assets/collision/COL_Lookout.glb       what is walked on
    assets/props/PROP_Tower.glb            the tower, finest (a round top of 24 x 16 squares)
    assets/props/PROP_Tower_LOD1.glb       coarser (12 x 8)
    assets/props/PROP_Tower_LOD2.glb       coarser still (6 x 4)
    assets/props/PROP_Tower_LOD3.glb       a plain box

Each version is a file of its own, named as Blender's exporter would name the
collections `PROP_Tower`, `PROP_Tower_LOD1` and so on: the game loads each only near
the distance it is drawn at. The tower's object in the level (`PropSpawn = "Tower"`)
has `LodHide = 150`: beyond 150 m it is not drawn, and no version is in memory. The
distances where the versions take over are the game's (`Tiles::prop_lods`).

Uses the small glTF writer of examples/fields/make-assets.py. Run from anywhere:
`python3 examples/lod/make-assets.py`.
"""
import importlib.util, os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("fields", os.path.join(HERE, "..", "fields", "make-assets.py"))
fields = importlib.util.module_from_spec(spec)
source = open(spec.origin).read().split("\nfor tile in TILES:")[0]
exec(compile(source, spec.origin, "exec"), fields.__dict__)
fields.HERE = HERE
Glb, box, ball, checker = fields.Glb, fields.box, fields.ball, fields.checker

glb = Glb()
grass = glb.material("Grass", (1.0, 1.0, 1.0), checker(32, (85, 140, 65, 255), (105, 160, 80, 255)))
positions = [(-260.0, 0.0, -30.0), (60.0, 0.0, -30.0), (-260.0, 0.0, 30.0), (60.0, 0.0, 30.0)]
glb.node("Ground", glb.mesh("Ground", positions, [(0, 2, 1), (1, 2, 3)], grass, [(0, 0), (40, 0), (0, 8), (40, 8)]))
glb.node("Tower", None, (0.0, 0.0, 8.0), {"PropSpawn": "Tower", "LodHide": 150.0})
glb.write(os.path.join(HERE, "assets", "levels", "LVL_Lookout.glb"))

glb = Glb()
dirt = glb.material("Dirt", (0.5, 0.4, 0.3))
glb.node("Ground", glb.mesh("Ground", positions, [(0, 2, 1), (1, 2, 3)], dirt))
glb.write(os.path.join(HERE, "assets", "collision", "COL_Lookout.glb"))

for suffix, around, up in (("", 24, 16), ("_LOD1", 12, 8), ("_LOD2", 6, 4), ("_LOD3", 0, 0)):
    glb = Glb()
    stone = glb.material("Stone", (1.0, 1.0, 1.0), checker(16, (200, 190, 170, 255), (150, 140, 130, 255)))
    positions, triangles = box((-1.5, 0.0, -1.5), (1.5, 12.0 if around else 15.0, 1.5))
    glb.node("Shaft", glb.mesh("Shaft", positions, triangles, stone, [(0.0, 0.0)] * len(positions)))
    if around:
        positions, triangles = ball(2.5, around, up)
        positions = [(x, y + 11.0, z) for x, y, z in positions]
        uvs = [(i % around / around, (i // around) / up) for i in range(len(positions))]
        glb.node("Top", glb.mesh("Top", positions, triangles, stone, uvs))
    glb.write(os.path.join(HERE, "assets", "props", f"PROP_Tower{suffix}.glb"))
