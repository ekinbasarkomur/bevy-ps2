# A scrolling 2D camera and parallax

Category: [Features](README.md) › Drawing 2D

## What it is

`Camera2d` is the point of the 2D world at the centre of the screen. Move it and every
quad, sprite, tile map and text moves the other way: a world wider than the screen. A
`Parallax` on an entity says how much of that movement it follows, so far hills move
slowly and a score stays put.

## Turn it on

Write to the [`Camera2d`](../reference.md#camera2d) resource, which every game with
`Ps2Plugin` has; it starts at (0, 0), where nothing changes for anything. Put a
[`Parallax`](../reference.md#parallax) component on what should not move with the world.

## Smallest example

```rust
use bevy_ps2::{Camera2d, Parallax};

fn follow(mut camera: ResMut<Camera2d>, heroes: Query<&Transform, With<Hero>>) {
    let Ok(hero) = heroes.single() else { return };
    // Keep it on whole pixels, and inside the level.
    camera.position.x = hero.translation.x.clamp(0.0, LEVEL_WIDTH - 640.0).round();
}

// The score stays where it is on the screen.
commands.spawn((Text::new("SCORE 0", 2, WHITE), Parallax::FIXED,
                Transform::from_xyz(-250.0, 230.0, 10.0)));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Camera2d::position` | (0, 0) | The point of the 2D world at the centre of the screen |
| no `Parallax` | (1, 1) | The entity is part of the world and moves with it |
| `Parallax(Vec2)` | | How much of the camera's movement the entity follows, left-right and up-down. `Parallax(Vec2::new(0.5, 1.0))`: half speed sideways |
| `Parallax::FIXED` | (0, 0) | Stays put on the screen: scores and menus |

## Blender properties

None: this is set in code.

## Example program

- [`tiles`](../examples/tiles.md): the camera follows a character along a meadow wider
  than the screen; hills and clouds move more slowly, and the HUD is `Parallax::FIXED`.
- [`screens`](../examples/screens.md): a HUD held in place with `Parallax::FIXED`.

## Used in

Every example in which `Camera2d` or `Parallax` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`screens`](../examples/screens.md) | `Parallax` at `examples/screens/src/lib.rs` line 485 |  |
| [`tiles`](../examples/tiles.md) | `Camera2d` at `examples/tiles/src/lib.rs` line 700; `Parallax` at line 446 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. Checked on PC and web.
- The guide puts its cost on a console at none (an estimate until measured).
- The camera moves things by whole pixels (its position times the factor, rounded), so
  tiles and sprites stay in step.
- It scrolls only: `position` is its one setting.
- It has nothing to do with [`Camera3d`](../reference.md#camera3d); 2D is always drawn
  after, and over, the 3D scene.

## Guide and reference

- Guide: [2D games: 5. A world wider than the screen](../2d.md#5-a-world-wider-than-the-screen)
- Reference: [`Camera2d`](../reference.md#camera2d),
  [`Parallax`](../reference.md#parallax)
- Related features: [Tile maps](tile-maps.md), [Text](text.md),
  [Anchors and the TV's safe area](safe-area.md)
