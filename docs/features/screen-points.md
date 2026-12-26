# World to screen and screen to world

Category: [Features](README.md) › Cameras

## What it is

The `View` resource is the viewpoint the last frame was drawn from. `world_to_screen`
turns a point of the world into 2D screen coordinates: a name over a character's head,
an arrow to a goal. `screen_to_ray` is the other way round: the line into the world
seen at a point of the screen, for picking with a pointer or a crosshair.

## Turn it on

Ask for `Res<View>` in a system: the plugin inserts the [`View`](../reference.md#view)
resource, so it is there in every game. There is nothing to add.

## Smallest example

```rust
fn name_tag(view: Res<View>, heroes: Query<&Transform, With<Hero>>,
            mut tags: Query<&mut Transform, (With<NameTag>, Without<Hero>)>) {
    let (Ok(hero), Ok(mut tag)) = (heroes.single(), tags.single_mut()) else { return };
    // Two metres above the feet. `None`: behind the camera.
    if let Some(at) = view.world_to_screen(hero.translation + Vec3::Y * 2.0) {
        tag.translation = at.extend(tag.translation.z);
    }
}

// The other way: the place on the level under a point of the screen.
let (from, direction) = view.screen_to_ray(cursor.0); // a Vec2, (0, 0) the centre
if let Some(hit) = collision.ray(from, direction, 100.0) { /* hit.point */ }
```

## Settings and defaults

There is nothing to set. The methods:

| Setting | Default | What it is |
|---|---|---|
| `world_to_screen(point)` | | Where a point is on screen: (0, 0) the centre, +y up, pixels. `None` behind the camera |
| `screen_to_ray(point)` | | Where the line starts (the camera) and its direction, length 1 |
| `half_size()` | | Half the screen in pixels: its top right corner, to keep an arrow at the edge |
| `eye()`, `lens()` | | Where the camera is and how it is turned; its field of view and distances |
| `View::new(&camera3d, &global_transform, &display)` | | The view from any camera, for this frame's place of one you move yourself |
| `aimed_at(&overlaps, level, reach, filter)` | | What is under the middle of the screen ([hit queries](hit-queries.md)) |

## Blender properties

None: this is set in code.

## Example program

- [`cameras`](../examples/cameras.md): a marker and a name over the character's head,
  and a ray from the screen onto the ground.
- [`targets`](../examples/targets.md): the crosshair's line into the world.

## Used in

Every example in which `.world_to_screen`, `.screen_to_ray` or `View` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `.world_to_screen` at `examples/cameras/src/lib.rs` line 418; `.screen_to_ray` at line 576; `View` at line 355 |  |
| [`debugs`](../examples/debugs.md) | `.world_to_screen` at `examples/debugs/src/script.rs` line 268; `View` at line 241 |  |
| [`display`](../examples/display.md) | `.world_to_screen` at `examples/display/src/lib.rs` line 267; `View` at line 243 |  |
| [`extras`](../examples/extras.md) | `.world_to_screen` at `examples/extras/src/lib.rs` line 397; `View` at line 396 |  |
| [`gleamway`](../examples/gleamway.md) | `.world_to_screen` at `examples/gleamway/src/world.rs` line 704; `View` at line 678 |  |
| [`lantern`](../examples/lantern.md) | `.world_to_screen` at `examples/lantern/src/lib.rs` line 439; `View` at line 413 |  |
| [`targets`](../examples/targets.md) | `.screen_to_ray` at `examples/targets/src/lib.rs` line 492; `View` at line 458 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- One matrix times a point.
- `Res<View>` is the last frame's view: a marker placed from it is one frame behind
  a moving camera.
- It is the renderer's own matrix, shake and blend included, so a marker lands on the
  pixel the point was drawn at.
- `screen_to_ray` with `Collision::ray` sees the level only.
- In a game that scrolls its 2D world, give the marker `Parallax::FIXED`.

## Guide and reference

- Guide: [Cameras: 8. A marker over a character's head](../camera.md#8-a-marker-over-a-characters-head),
  [9. Picking](../camera.md#9-picking-from-the-screen-into-the-world)
- Reference: [`View`](../reference.md#view), [`Hit`](../reference.md#hit),
  [`Parallax`](../reference.md#parallax)
- Related features: [Rays](rays.md), [Hit queries: shots and swings](hit-queries.md),
  [Text](text.md), [A scrolling 2D camera and parallax](camera-2d.md)
