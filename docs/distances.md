# Distances: load, spawn, draw

A large world does not fit in a PS2 all at once, and the console cannot draw all of it
every frame. Three distances round the player decide what a thing costs. Each one is
inside the one before it.

| Distance | Outside it | Inside it | What it saves |
|---|---|---|---|
| **Load** (say 500 m) | The asset is not in memory | Its model, textures and collision are in memory. The object is not in the world yet | Memory |
| **Spawn** (say 100 m) | The object does not exist. Nothing of it is updated | The object exists: it moves, animates, thinks and collides | CPU time for game logic |
| **Draw** (say 80 m) | The object exists and is updated, but is not drawn | It is drawn | Drawing: the work for every corner and every pixel |

The numbers are only examples. Every game sets its own, for the whole game, for a kind
of object, or for one object.

A sensible order is load ≥ spawn ≥ draw.

## Which one do I want?

| I want | Use |
|---|---|
| Far assets out of memory | The load distance |
| Far things not to exist at all | The spawn distance |
| A far guard to keep patrolling, without paying to draw it | Keep it inside the spawn distance and outside the draw distance |
| Far things drawn with fewer corners | Levels of detail ([docs/lod.md](lod.md)) |
| Hide one thing myself, whatever the distance | [`Hidden`](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) |

The line between spawn and draw is the one that is easy to get wrong. Outside the
**spawn** distance the object is gone, so there is nothing to update. Outside the
**draw** distance the object is still there and its systems still run. Only the
drawing stops.

## Load distance

Loading reads a file and fills memory, so it is spread over several frames, nearest
first, with a budget for each frame. An asset is loaded a little before it is needed
and unloaded a little after it is not, so that walking along the edge does not load
and unload again and again.

## Spawn distance

When the player comes within the spawn distance, the entity is made from an asset that
is already in memory, which is quick. When the player leaves, the entity is removed. A
message says when each happens, so a game can keep what it needs to remember (an
opened chest, a guard that was knocked out).

## Draw distance

This is for drawing speed. What is wholly outside the radius is skipped before any work
is done for its corners.

One object is drawn whole or not at all. A ground mesh 512 m across is one object, so
by itself it would always be drawn whole. For that the asset converter cuts a large
level mesh into pieces of a size the game chooses, and each piece is skipped or drawn
by itself.

- A piece that the radius crosses is drawn whole. Nothing is clipped at the radius:
  clipping would be extra work, and the purpose is to do less.
- So the edge of what is drawn is as rough as a piece is large. A good piece size is a
  quarter to a half of the draw distance.
- Fog that ends just inside the draw distance hides the edge ([fog](effects/fog.md#fog-by-distance)).
- The distance is measured to the nearest point of an object's bounds, not to its
  middle. The piece under the player's feet is always drawn.

## With levels of detail

Levels of detail work inside the draw distance. Near things use their finest version,
far things a coarser one, and things beyond the draw distance none at all. A level of
detail also has a load distance of its own: the finest version of a far tower need not
be in memory.

## In Blender

Each distance can be set on an object with a custom property: `LoadRadius`,
`SpawnRadius` and `DrawDistance`, in metres. An object without one uses the game's
setting.

## Status

| Part | Status |
|---|---|
| Load and spawn distances, tiles, levels of detail by distance | Built on PC and web, being merged for 0.13. Not run on a console |
| Draw distance and level meshes cut into pieces | Being built for 0.13. Not run on a console |

The pages of each part, with their settings and examples, are linked here when they
land.
