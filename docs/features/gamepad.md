# The controller

Category: [Features](README.md) › Input

## What it is

The controller in port 1 is a Bevy `Gamepad`. The plugin reads it at the start of
every frame, so game code is ordinary Bevy: buttons that are held, buttons that went
down this frame, two sticks and a d-pad.

## Turn it on

Nothing to switch on: `Ps2Plugin` reads the controllers in every game. The `Gamepad`
entity appears when a controller is plugged in and goes when it is pulled out, so
always go through a query.

## Smallest example

```rust
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};

fn steer(gamepads: Query<&Gamepad>, mut players: Query<&mut Transform, With<Player>>) {
    // No controller plugged in: no Gamepad entity, and nothing to do.
    let Some(gamepad) = gamepads.iter().next() else { return };
    let mut walk = gamepad.left_stick();              // Vec2, each axis −1..1, up is +y
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad();                        // a worn stick never rests at exactly 0
    }
    if gamepad.just_pressed(GamepadButton::South) { /* ✕ went down this frame: jump */ }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `pressed`, `just_pressed`, `just_released` | | Held; went down this frame; came up this frame |
| `left_stick()`, `right_stick()`, `dpad()` | | A `Vec2`, each axis −1 to 1, up and right positive |
| `controllers.set_dead_zone(port, zone)` | `DeadZone::NONE` | How much of a stick's travel reads as (0, 0) and as all the way |
| `DeadZone::new(inner, outer)` | | For example `DeadZone::new(0.2, 0.95)` |
| `controllers.enable_pressure()` | off | `Gamepad::get(button)` then runs from just above 0 to 1 on a DualShock 2; otherwise a button that is down reads 1 |

The names of the buttons (✕ is `South`, R1 is `RightTrigger`) are in the guide's
[table of buttons](../input.md#buttons).

## Blender properties

None: this is set in code.

## Example program

- [`quads`](../examples/quads.md): a player square moved with the left stick or d-pad.
- [`players`](../examples/players.md): a dead zone and button pressure, with two
  controllers.
- [`gamepad`](../examples/gamepad.md): the controller without Bevy, through `ps2-pad`.

## Used in

Every example in which `Gamepad`, `GamepadButton` or `DeadZone` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Gamepad` at `examples/aim/src/lib.rs` line 295; `GamepadButton` at line 116 |  |
| [`aim-targets`](../examples/aim-targets.md) | `Gamepad` at `examples/aim-targets/src/lib.rs` line 259 |  |
| [`beep`](../examples/beep.md) | `Gamepad` at `examples/beep/src/lib.rs` line 87; `GamepadButton` at line 101 |  |
| [`bricks`](../examples/bricks.md) | `Gamepad` at `examples/bricks/src/lib.rs` line 236; `GamepadButton` at line 261 |  |
| [`bumps`](../examples/bumps.md) | `Gamepad` at `examples/bumps/src/lib.rs` line 370; `GamepadButton` at line 407 |  |
| [`cameras`](../examples/cameras.md) | `Gamepad` at `examples/cameras/src/lib.rs` line 307; `GamepadButton` at line 324 |  |
| [`climb`](../examples/climb.md) | `Gamepad` at `examples/climb/src/lib.rs` line 278; `GamepadButton` at line 332 |  |
| [`debugs`](../examples/debugs.md) | `GamepadButton` at `examples/debugs/src/script.rs` line 88 |  |
| [`echoes`](../examples/echoes.md) | `Gamepad` at `examples/echoes/src/lib.rs` line 178; `GamepadButton` at line 220 |  |
| [`embers`](../examples/embers.md) | `Gamepad` at `examples/embers/src/lib.rs` line 377; `GamepadButton` at line 404 |  |
| [`feet`](../examples/feet.md) | `Gamepad` at `examples/feet/src/lib.rs` line 247; `GamepadButton` at line 272 |  |
| [`forage`](../examples/forage.md) | `Gamepad` at `examples/forage/src/lib.rs` line 303; `GamepadButton` at line 328 |  |
| [`gallery`](../examples/gallery.md) | `Gamepad` at `examples/gallery/src/lib.rs` line 170; `GamepadButton` at line 184 |  |
| [`gleamway`](../examples/gleamway.md) | `Gamepad` at `examples/gleamway/src/demo.rs` line 197; `GamepadButton` at line 76 |  |
| [`hopper`](../examples/hopper.md) | `Gamepad` at `examples/hopper/src/lib.rs` line 209; `GamepadButton` at line 250 |  |
| [`jukebox`](../examples/jukebox.md) | `Gamepad` at `examples/jukebox/src/lib.rs` line 181; `GamepadButton` at line 201 |  |
| [`launches`](../examples/launches.md) | `Gamepad` at `examples/launches/src/lib.rs` line 184; `GamepadButton` at line 196 |  |
| [`layers`](../examples/layers.md) | `Gamepad` at `examples/layers/src/lib.rs` line 198; `GamepadButton` at line 209 |  |
| [`ledges`](../examples/ledges.md) | `Gamepad` at `examples/ledges/src/lib.rs` line 286; `GamepadButton` at line 308 |  |
| [`levels`](../examples/levels.md) | `Gamepad` at `examples/levels/src/lib.rs` line 424; `GamepadButton` at line 453 |  |
| [`menu`](../examples/menu.md) | `Gamepad` at `examples/menu/src/lib.rs` line 349; `GamepadButton` at line 358 |  |
| [`motor`](../examples/motor.md) | `Gamepad` at `examples/motor/src/lib.rs` line 436; `GamepadButton` at line 449 |  |
| [`music`](../examples/music.md) | `Gamepad` at `examples/music/src/lib.rs` line 60; `GamepadButton` at line 63 |  |
| [`players`](../examples/players.md) | `Gamepad` at `examples/players/src/lib.rs` line 236; `GamepadButton` at line 152; `DeadZone` at line 157 |  |
| [`puppet`](../examples/puppet.md) | `Gamepad` at `examples/puppet/src/lib.rs` line 135; `GamepadButton` at line 154 |  |
| [`quads`](../examples/quads.md) | `Gamepad` at `examples/quads/src/lib.rs` line 123; `GamepadButton` at line 141 |  |
| [`rally`](../examples/rally.md) | `Gamepad` at `examples/rally/src/lib.rs` line 267; `GamepadButton` at line 275 |  |
| [`scene`](../examples/scene.md) | `Gamepad` at `examples/scene/src/lib.rs` line 175; `GamepadButton` at line 196 |  |
| [`screens`](../examples/screens.md) | `Gamepad` at `examples/screens/src/lib.rs` line 770; `GamepadButton` at line 310 |  |
| [`sparks`](../examples/sparks.md) | `Gamepad` at `examples/sparks/src/lib.rs` line 122; `GamepadButton` at line 140 |  |
| [`sprites`](../examples/sprites.md) | `Gamepad` at `examples/sprites/src/lib.rs` line 163 |  |
| [`stress`](../examples/stress.md) | `Gamepad` at `examples/stress/src/lib.rs` line 126; `GamepadButton` at line 159 |  |
| [`sweeps`](../examples/sweeps.md) | `Gamepad` at `examples/sweeps/src/lib.rs` line 283 |  |
| [`targets`](../examples/targets.md) | `Gamepad` at `examples/targets/src/lib.rs` line 348; `GamepadButton` at line 392 |  |
| [`tiles`](../examples/tiles.md) | `Gamepad` at `examples/tiles/src/lib.rs` line 582; `GamepadButton` at line 603 |  |
| [`tweens`](../examples/tweens.md) | `Gamepad` at `examples/tweens/src/lib.rs` line 309; `GamepadButton` at line 313 |  |
| [`walker`](../examples/walker.md) | `Gamepad` at `examples/walker/src/lib.rs` line 341; `GamepadButton` at line 351 |  |

## Cost and limits

- Console status: reading one controller's buttons and sticks is **run on a real
  PlayStation 2**. The dead zone and button pressures are built for the console, not
  run on one yet.
- Read once a frame for the two ports, before the game's systems. Only what changed is
  written to the `Gamepad`, so a controller nobody touches costs a comparison.
- The plugin does not add Bevy's `InputPlugin`: `GamepadSettings` changes nothing, and
  of Bevy's gamepad messages only `GamepadConnectionEvent` and `GamepadRumbleRequest`
  are sent.
- No multitap, and no controllers other than the standard pad.

## Guide and reference

- Guide: [Input](../input.md), [Buttons](../input.md#buttons),
  [A dead zone for the sticks](../input.md#a-dead-zone-for-the-sticks),
  [Pressure-sensitive buttons](../input.md#pressure-sensitive-buttons)
- Reference: [`Controllers`](../reference.md#controllers),
  [`DeadZone`](../reference.md#deadzone), [`Port`](../reference.md#port)
- Related features: [Keyboard and mouse as the controller](keyboard-and-mouse.md),
  [A second controller](second-controller.md), [An action map](action-map.md),
  [Rumble](rumble.md)
