# Rumble

Category: [Features](README.md) › Input

## What it is

A controller has two motors. Bevy's own request drives them: the game sends a
`GamepadRumbleRequest` for the controller's entity, with a strength and a length of
time, and the rumble ends by itself.

## Turn it on

Nothing to switch on: the plugin answers `GamepadRumbleRequest` in every game. Write
the message.

## Smallest example

```rust
use bevy_input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use core::time::Duration;

fn bump(mut rumbles: MessageWriter<GamepadRumbleRequest>,
        gamepads: Query<(Entity, &Port), With<Gamepad>>) {
    for (gamepad, port) in &gamepads {
        if *port == Port::ONE {
            rumbles.write(GamepadRumbleRequest::Add {
                gamepad,
                duration: Duration::from_millis(200),
                intensity: GamepadRumbleIntensity { strong_motor: 0.6, weak_motor: 1.0 },
            });
        }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `strong_motor` | | The large motor, a strength from 0 to 1 |
| `weak_motor` | | The small motor, which is only on or off: any value above 0 switches it on |
| `duration` | | How long; the rumble ends by itself |
| `GamepadRumbleRequest::Stop { gamepad }` | | Ends every rumble of that controller |
| `controllers.rumble(port)` | | What the motors were last asked to do: small motor on, large motor's strength (0 to 255) |

## Blender properties

None: this is set in code.

## Example program

- [`players`](../examples/players.md): a button shakes that player's controller for a
  moment.

## Used in

Every example in which `GamepadRumbleRequest` or `.rumble` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`players`](../examples/players.md) | `GamepadRumbleRequest` at `examples/players/src/lib.rs` line 234; `.rumble` at line 208 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Several rumbles at once add up: four per controller; a fifth replaces the one that
  would end first.
- The motors stop when the controller is pulled out and when the game ends, whether by
  `AppExit`, a finished test or a panic.
- The first rumble after a controller is plugged in starts a few frames late.
- In a browser the request goes to the gamepad if it can vibrate. The keyboard, the
  mouse and the PC build ignore it.

## Guide and reference

- Guide: [Input: Rumble](../input.md#rumble)
- Reference: [`Controllers`](../reference.md#controllers), [`Port`](../reference.md#port)
- Related features: [The controller](gamepad.md),
  [A second controller](second-controller.md), [Camera shake](camera-shake.md)
