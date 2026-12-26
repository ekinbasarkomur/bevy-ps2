# Tile maps

Category: [Features](README.md) › Drawing 2D

## What it is

A `TileMap` is a level drawn as a grid of tiles from one sprite sheet. Each cell holds a
number: 0 for nothing, `n` for frame `n - 1` of the sheet. The map can be far larger
than the screen, and it answers the questions walking needs: which tile is here, is it
solid, may a body stand there.

## Turn it on

Spawn a [`TileMap`](../reference.md#tilemap) with a `Transform`, which is the map's
**top-left corner**. Its drawing is a job enlisted when the first `TileMap` appears: a
game that never spawns one has no tile map code and spends no time on it.

## Smallest example

```rust
use bevy_ps2::{SpriteSheet, TileMap};

let tiles = SpriteSheet::grid(display.load_image_asset("tiles.qoi")?, 16, 16, 4, 2);
// Each tile 32x32 pixels on screen. Tiles 1, 2 and 3 are solid.
let map = TileMap::from_csv(tiles, (32, 32), include_str!("level.csv"))
    .unwrap_or_else(|error| panic!("level.csv: {error:?}"))
    .with_solid(&[1, 2, 3]);
commands.spawn((map, Transform::from_xyz(-320.0, 256.0, 1.0)));
```

`level.csv` is one line per row, numbers separated by commas.

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `TileMap::from_csv(sheet, tile_size, text)` | | Reads the rows; `Err(`[`TileMapError`](../reference.md#tilemaperror)`)` says what is wrong and where |
| `TileMap::new(sheet, tile_size, columns, rows)` | all cells 0 | An empty map, filled with `set_tile(column, row, tile)` |
| `tile_size` | | Width and height of a tile on screen, in pixels |
| `tint`, `opacity` | white, 255 | As for a sprite, for the whole map |
| `.with_solid(&[..])`, `.set_solid(tile, bool)` | none solid | Which tile numbers block the way |
| `Transform::translation.z` | | The map's layer; rotation and scale are ignored |

Asking the map takes the map entity's `Transform` (`at`) and a point of the world:
`tile_at(at, point)`, `solid_at(at, point)`, `cell_at(at, point)`, and
`blocked(at, centre, size)` for a rectangle (touching an edge does not count).

## Blender properties

None: this is set in code. The text can be copied from a Tiled `.tmx` layer
(`<data encoding="csv">`, one tileset).

## Example program

- [`tiles`](../examples/tiles.md): a meadow read from `level.csv` with solid tiles to
  stand on and bump into, and a second map of far hills made in code.

## Used in

Every example in which `TileMap`, `TileMapError` or `SpriteSheet` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](../examples/embers.md) | `SpriteSheet` at `examples/embers/src/lib.rs` line 137 |  |
| [`extras`](../examples/extras.md) | `SpriteSheet` at `examples/extras/src/lib.rs` line 272 |  |
| [`forage`](../examples/forage.md) | `SpriteSheet` at `examples/forage/src/lib.rs` line 264 |  |
| [`screens`](../examples/screens.md) | `SpriteSheet` at `examples/screens/src/lib.rs` line 178 |  |
| [`tiles`](../examples/tiles.md) | `TileMap` at `examples/tiles/src/lib.rs` line 425; `SpriteSheet` at line 385 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. Checked on PC and web
  through the software model of the graphics chip.
- Only the tiles on screen are sent to the graphics chip, as one run of sprites: 4
  register writes per tile on screen, where a sprite costs 7 (an estimate until
  measured).
- Tile numbers go up to 1023; a map has at most 65536 cells (256 by 256). The numbers
  are allocated once, when the map is made.
- One layer per map (use two maps with different `z`), no animated tiles (call
  `set_tile`), no tiles mirrored per cell.
- Tiled's JSON and its "export as CSV" are not read.

## Guide and reference

- Guide: [2D games: 4. A level made of tiles](../2d.md#4-a-level-made-of-tiles)
- Reference: [`TileMap`](../reference.md#tilemap),
  [`TileMapError`](../reference.md#tilemaperror),
  [`SpriteSheet`](../reference.md#spritesheet)
- Related features: [Sprite sheets and animation](sprite-animation.md),
  [A scrolling 2D camera and parallax](camera-2d.md)
