# Level collision from Blender

Category: [Features](README.md) › Collision and movement

## What it is

A level is two collections with the same name: `LVL_Yard` is what you see, `COL_Yard`
what you bump into. The `COL_` collection's triangles become the level's `Collision`,
which the game asks questions: how high is the floor here, where does this ball end up
when it is pushed out of the walls. A level made in code builds its own from triangles.

## Turn it on

Make a `COL_<Name>` collection beside `LVL_<Name>` and load the level with
`Scenes::load_level`; `scenes.collision(level)` is then its
[`Collision`](../reference.md#collision). It costs nothing until it is asked.

## Smallest example

```rust
let level = scenes
    .load_level("Yard", &mut display, &mut meshes)
    .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
scenes.spawn(level, &mut commands);

fn somewhere(scenes: Res<Scenes>, level: Res<Level>) {
    let Some(collision) = scenes.collision(level.0) else { return };
    let floor = collision.ground(Vec3::new(2.0, 1.0, -3.0), 0.3); // Option<f32>
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `ground(point, step)` | | The height of the floor under a point; `None` over a hole |
| `push_out(centre, radius)` | | Moves a ball out of any wall it overlaps |
| `Collision::from_triangles(triangles)` | | Collision for a level made in code; corners anticlockwise seen from the front |
| `scenes.add_collision(collision)` | | Gives such a level a `SceneId` like a loaded one |
| `scenes.set_collision(level, collision)` | | Puts new collision in a level's place (a door that opened) |
| Lookup cell | 4 m | The side of the squares the triangles are kept in |
| `scenes.use_converter_cells(on)` | off | Use the cell the converter chose for each `COL_` file instead |
| Floor or wall | 60° | A surface within 60° of level is floor, otherwise wall |

## Blender properties

- [`COL_<Name>` collections](../properties/COL.md): what to collide with; never drawn.
- [`ColliderMarker`](../properties/ColliderMarker.md): an object of the level that
  counts as collision too and is not drawn.

## Example program

- [`scene`](../examples/scene.md): a walk-around on `COL_Hamlet`, with a
  `ColliderMarker` object.
- [`hopper`](../examples/hopper.md): jumping across a pond on `COL_Pond`.
- [`bumps`](../examples/bumps.md): a yard made in code, built again when a door opens.

## Used in

Every example in which `Collision`, `.ground` or `.push_out` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Collision` at `examples/aim/src/lib.rs` line 208 |  |
| [`blends`](../examples/blends.md) | `.ground` at `examples/blends/src/lib.rs` line 240 |  |
| [`bumps`](../examples/bumps.md) | `Collision` at `examples/bumps/src/lib.rs` line 82; `.ground` at line 393 |  |
| [`cameras`](../examples/cameras.md) | `Collision` at `examples/cameras/src/lib.rs` line 200 |  |
| [`climb`](../examples/climb.md) | `Collision` at `examples/climb/src/lib.rs` line 101; `.ground` at line 504 |  |
| [`debugs`](../examples/debugs.md) | `Collision` at `examples/debugs/src/lib.rs` line 142 |  |
| [`dusk`](../examples/dusk.md) | `.ground` at `examples/dusk/src/lib.rs` line 152 |  |
| [`feet`](../examples/feet.md) | `Collision` at `examples/feet/src/lib.rs` line 189; `.ground` at line 194 |  |
| [`gleamway`](../examples/gleamway.md) | `Collision` at `examples/gleamway/src/world.rs` line 241; `.push_out` at line 640 |  |
| [`hopper`](../examples/hopper.md) | `Collision` at `examples/hopper/src/lib.rs` line 409; `.ground` at line 236; `.push_out` at line 423 |  |
| [`lantern`](../examples/lantern.md) | `Collision` at `examples/lantern/src/lib.rs` line 270; `.ground` at line 573 |  |
| [`ledges`](../examples/ledges.md) | `Collision` at `examples/ledges/src/lib.rs` line 112; `.ground` at line 452 |  |
| [`motor`](../examples/motor.md) | `Collision` at `examples/motor/src/lib.rs` line 314 |  |
| [`scene`](../examples/scene.md) | `.ground` at `examples/scene/src/lib.rs` line 332; `.push_out` at line 334 |  |
| [`sweeps`](../examples/sweeps.md) | `Collision` at `examples/sweeps/src/lib.rs` line 121 |  |
| [`targets`](../examples/targets.md) | `Collision` at `examples/targets/src/lib.rs` line 207 |  |
| [`walker`](../examples/walker.md) | `Collision` at `examples/walker/src/lib.rs` line 254 |  |

## Cost and limits

- Console status: loading a `COL_` collection, `ground` and `push_out` have **run on a
  real PlayStation 2**; the other questions are built for the console, not run on one
  yet.
- At most 65,535 triangles and 64 squares a side. A wider level still works, with
  larger squares and more triangles tried: cut a large world into tiles of 512 m or less.
- Keep `COL_` plain: boxes and ramps, a few hundred triangles.
- `Collision` is not edited in place: build it again when something changes, not every
  frame (building allocates).
- A tall level with many floors above each other has all of them in the same squares.

## Guide and reference

- Guide: [Collision: 1. Level collision from Blender](../collision.md#1-level-collision-from-blender),
  [Costs and limits](../collision.md#6-costs-and-limits)
- Reference: [`Collision`](../reference.md#collision), [`Scenes`](../reference.md#scenes),
  [`CollisionStats`](../reference.md#collisionstats)
- Related features: [Rays](rays.md), [Sweeps: things that move](sweeps.md),
  [The character controller](character-controller.md), [Grab points and vaulting](grab-points.md)
