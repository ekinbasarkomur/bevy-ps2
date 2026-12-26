# The character controller

Category: [Features](README.md) › Collision and movement

## What it is

`Character` is a component that walks an entity over a level's collision. Each frame
the game says where it wants to go and whether it jumps; the character slides along
walls, steps onto kerbs, falls and lands. It can be a ball at the waist or a capsule
from feet to head, can crouch, and can refuse to walk off a high edge.

## Turn it on

Spawn a [`Character`](../reference.md#character) on an entity whose `Transform` is
where its feet are, and call `walk` once a frame. There is no system: the game makes
the call. (To have the engine make it, see [Characters moved by intent](move-intent.md).)

## Smallest example

```rust
commands.spawn((Player, Character::default(), Transform::from_translation(start)));

// Each frame, with the level's collision:
let velocity = Vec3::new(stick.x, 0.0, -stick.y) * 4.5; // metres a second
let jump = gamepad.just_pressed(GamepadButton::South);
at.translation = character.walk(collision, at.translation, velocity, jump, time.delta_secs());
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `radius` | 0.35 | Half its width |
| `waist` | 0.65 | How far above the feet the ball's middle is |
| `height` | 1.7 | A ceiling this far above the feet stops a jump |
| `step` | 0.3 | A ledge this high is stepped onto |
| `max_slope` | 60 | Degrees from level; steeper ground is a wall |
| `gravity` | 20 | Metres a second lost each second |
| `jump` | 7.5 | Metres a second upwards when a jump starts |
| `shape` | `CharacterShape::Ball` | `Capsule`: an upright capsule moved by sweeps |
| `max_drop` | `None` | The ledge guard: `Some(metres)` refuses a deeper drop |
| `crouch_height` | 1.0 | How tall it is while crouching; `crouch(collision, feet, held)` crouches |
| `grounded`, `rising`, `crouching`, `held_at_ledge` | | Read them: what the last walk left |

## Blender properties

None: this is set in code.

A `Character` property is planned and not read yet; spawn the component at a
[spawn point](spawn-points.md).

## Example program

- [`bumps`](../examples/bumps.md): walks, climbs a kerb and a ramp, jumps a gap.
- [`walker`](../examples/walker.md): a capsule that crouches under a beam, climbs
  stairs and is held at a high ledge.
- [`hopper`](../examples/hopper.md): jumping across a pond.

## Used in

Every example in which `Character`, `CharacterShape` or `.walk` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `Character` at `examples/bumps/src/lib.rs` line 317; `.walk` at line 392 |  |
| [`cameras`](../examples/cameras.md) | `Character` at `examples/cameras/src/lib.rs` line 211; `.walk` at line 393 |  |
| [`forage`](../examples/forage.md) | `.walk` at `examples/forage/src/lib.rs` line 317 |  |
| [`gleamway`](../examples/gleamway.md) | `Character` at `examples/gleamway/src/world.rs` line 290; `.walk` at line 636 |  |
| [`hopper`](../examples/hopper.md) | `Character` at `examples/hopper/src/lib.rs` line 93; `.walk` at line 235 |  |
| [`motor`](../examples/motor.md) | `Character` at `examples/motor/src/lib.rs` line 323; `CharacterShape` at line 324 |  |
| [`scene`](../examples/scene.md) | `Character` at `examples/scene/src/lib.rs` line 124; `.walk` at line 222 |  |
| [`tiles`](../examples/tiles.md) | `.walk` at `examples/tiles/src/lib.rs` line 589 |  |
| [`walker`](../examples/walker.md) | `Character` at `examples/walker/src/lib.rs` line 260; `CharacterShape` at line 261; `.walk` at line 350 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. (`hopper` and `scene`
  ran on a console before they moved to `Character`, not since.)
- Measured on a PC only: the ball about 0.1 µs a walk, the capsule about 0.5 µs.
- It does not see `Collider`s, moving platforms or other characters.
- It walks on one `Collision`.
- The ball does not feel a wall lower than `waist − radius` or a beam above
  `waist + radius`; the capsule does.
- Over a hole it falls for ever: what a fall means is the game's business.
- A frame longer than a twentieth of a second counts as a twentieth.

## Guide and reference

- Guide: [Collision: 5. The character controller](../collision.md#5-the-character-controller),
  [A capsule, crouching and a ledge guard](../collision.md#a-capsule-crouching-and-a-ledge-guard)
- Reference: [`Character`](../reference.md#character),
  [`CharacterShape`](../reference.md#charactershape)
- Related features: [Characters moved by intent](move-intent.md),
  [Level collision from Blender](level-collision.md), [Sweeps: things that move](sweeps.md),
  [A camera that follows](follow-camera.md)
