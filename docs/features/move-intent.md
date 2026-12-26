# Characters moved by intent

Category: [Features](README.md) › Collision and movement

## What it is

With a `MoveIntent` on an entity the game only says what the character wants: a
direction, run, jump, crouch. The engine crouches and walks it on the level's
collision, writes a `CharacterState` to read, and sends messages for jumps, landings
and a ledge. A player, a guard or a sheep is the same component, written by a
controller or by the game's own logic.

## Turn it on

Spawn a [`MoveIntent`](../reference.md#moveintent). It brings a `Character`, a
`CharacterState` and a `Transform` unless the entity has them. The job is enlisted
when the first one appears: a game without a `MoveIntent` has none of this code.

## Smallest example

```rust
commands.spawn((Player, MoveIntent::default(), Transform::from_translation(start)));

fn control(gamepads: Query<&Gamepad>, mut players: Query<&mut MoveIntent, With<Player>>) {
    let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    intent.wish = pad.left_stick();                         // x right, y forwards
    intent.run = pad.pressed(GamepadButton::RightTrigger);
    intent.jump = pad.just_pressed(GamepadButton::South);
    intent.crouch = pad.pressed(GamepadButton::East);
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `wish` | zero | Where it wants to go, as a stick says it; length 1 is full speed |
| `run`, `jump`, `crouch` | `false` | `jump` is taken by the engine: `false` again after the move |
| `walk_speed`, `run_speed`, `crouch_speed` | 4.0, 6.5, 2.5 | Metres a second at full stick |
| `go(direction)`, `head_for(from, to)`, `stop()` | | For characters the game's logic moves |
| [`MoveRelativeTo(camera)`](../reference.md#moverelativeto) | forwards is −z | "Forwards" is away from that camera |
| [`FaceMovement { turn_speed }`](../reference.md#facemovement) | 10 | Turns the entity to where it goes, radians a second |
| [`WalkOn(level)`](../reference.md#walkon) | the level in play | Which level, when several are loaded |
| [`CharacterState`](../reference.md#characterstate) | `Idle` | `Idle`, `Walking`, `Running`, `Crouching`, `Rising`, `Falling`; read with `Changed` |

## Blender properties

None: this is set in code.

## Example program

- [`motor`](../examples/motor.md): a player moved from the controller, a patrol and a
  hopper moved by a few lines each; states and messages counted.

## Used in

Every example in which `MoveIntent`, `CharacterState`, `collision_for` or `Character` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](../examples/bumps.md) | `Character` at `examples/bumps/src/lib.rs` line 317 |  |
| [`cameras`](../examples/cameras.md) | `Character` at `examples/cameras/src/lib.rs` line 211 |  |
| [`gleamway`](../examples/gleamway.md) | `Character` at `examples/gleamway/src/world.rs` line 290 |  |
| [`hopper`](../examples/hopper.md) | `Character` at `examples/hopper/src/lib.rs` line 93 |  |
| [`motor`](../examples/motor.md) | `MoveIntent` at `examples/motor/src/lib.rs` line 321; `CharacterState` at line 182; `Character` at line 323 |  |
| [`scene`](../examples/scene.md) | `Character` at `examples/scene/src/lib.rs` line 124 |  |
| [`walker`](../examples/walker.md) | `Character` at `examples/walker/src/lib.rs` line 260 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- It costs what the walks cost and a few comparisons each; nothing is allocated per
  frame.
- The move happens after `Update`: messages ([`Jumped`](../reference.md#jumped),
  [`Landed`](../reference.md#landed), [`HeldAtLedge`](../reference.md#heldatledge)) are
  read the frame after.
- A system that reads a message before any `MoveIntent` exists needs
  `app.add_message::<Landed>()` in the game.
- The entity must not have a parent that is moved or turned.
- Characters do not see each other or `Collider`s.
- Not yet: a `Character` property in Blender. It is planned and not read today.
- With two levels loaded and no `WalkOn`, the character stays where it is.

## Guide and reference

- Guide: [Collision: Moving by intent](../collision.md#moving-by-intent-components)
- Reference: [`MoveIntent`](../reference.md#moveintent),
  [`CharacterState`](../reference.md#characterstate),
  [`collision_for`](../reference.md#collision_for), [`Character`](../reference.md#character)
- Related features: [The character controller](character-controller.md),
  [A camera that follows](follow-camera.md), [Animations from Blender](animations.md)
