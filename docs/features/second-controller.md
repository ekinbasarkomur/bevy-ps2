# A second controller

Category: [Features](README.md) › Input

## What it is

Each plugged-in controller is an entity with a `Gamepad`. The entity also has a
`Port`, which says which socket it is in, so a game for two players knows whose
buttons it is reading.

## Turn it on

Nothing to switch on: the plugin reads both ports in every game. Query for
[`Port`](../reference.md#port) beside `Gamepad`.

## Smallest example

```rust
use bevy_ps2::Port;

fn read(gamepads: Query<(&Gamepad, &Port)>) {
    for (gamepad, port) in &gamepads {
        if *port == Port::TWO && gamepad.just_pressed(GamepadButton::Start) {
            /* player 2 joins */
        }
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Port::ONE`, `Port::TWO` | | The two sockets, as the console numbers them; inside, `Port(0)` and `Port(1)` |
| `gamepads.iter().next()` | | Whichever controller is plugged in: enough for a game for one player |
| `GamepadConnectionEvent` | | Bevy's message for plugging in and pulling out, one for each controller |
| `actions.player(port)` | | With an [action map](action-map.md), actions are asked for per port |
| `controllers.set_dead_zone(port, zone)` | `DeadZone::NONE` | A dead zone per port |

## Blender properties

None: this is set in code.

## Example program

- [`players`](../examples/players.md): two controllers, each moving a square of their
  own, driven by recorded input.

## Used in

Every example in which `Port` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Port` at `examples/aim/src/lib.rs` line 308 |  |
| [`cameras`](../examples/cameras.md) | `Port` at `examples/cameras/src/lib.rs` line 226 |  |
| [`debugs`](../examples/debugs.md) | `Port` at `examples/debugs/src/script.rs` line 214 |  |
| [`gleamway`](../examples/gleamway.md) | `Port` at `examples/gleamway/src/demo.rs` line 217 |  |
| [`menu`](../examples/menu.md) | `Port` at `examples/menu/src/lib.rs` line 169 |  |
| [`motor`](../examples/motor.md) | `Port` at `examples/motor/src/lib.rs` line 336 |  |
| [`players`](../examples/players.md) | `Port` at `examples/players/src/lib.rs` line 157 |  |
| [`screens`](../examples/screens.md) | `Port` at `examples/screens/src/lib.rs` line 365 |  |
| [`walker`](../examples/walker.md) | `Port` at `examples/walker/src/lib.rs` line 284 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Two controllers at most: the multitap is not supported.
- The entity stays, without its `Gamepad`, while the controller is out, so
  `Query<&Port>` still knows whose event it is.
- In a browser the keyboard, the mouse and the first gamepad are port 1; a second
  gamepad is port 2. The PC's window has port 1 only, from the keyboard and mouse.
- On a PC, in a test, the controllers are recordings.
- No split screen.

## Guide and reference

- Guide: [Input: A second controller](../input.md#a-second-controller)
- Reference: [`Port`](../reference.md#port), [`Controllers`](../reference.md#controllers)
- Related features: [The controller](gamepad.md), [An action map](action-map.md),
  [Rumble](rumble.md), [Recorded input and games that play by themselves](recorded-input.md)
