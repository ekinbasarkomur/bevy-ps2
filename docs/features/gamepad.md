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
