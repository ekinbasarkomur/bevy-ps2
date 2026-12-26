# `players`

Category: [Examples](README.md) › Input

## What it shows

Two players, two controllers: each moves a square of their own. It is the example to read
for a second controller, an action map, rumble, pressure, a dead zone and input played
back from a recording.

## Picture

![The example players on screen](../images/examples/players.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc players --run` |
| In a browser | `./x web players --run` |
| On a console | `./x ps2 players --release --run` |
| Its checks | `./x pc players --test`, `./x web players --test`, `./x ps2 players --release --test` |

## Controls

Left stick or d-pad: move. Cross: hop. Circle: rumble. START: swap Cross and Triangle. A
second controller is player 2. In a test and on a console a recording plays the first
seconds.

## What it checks

15 checks (`./x pc players --test`); the program prints each with `ok` or `FAIL`:

- both controllers are gamepads, each with its port
- player 1 went right on the stick and down on the d-pad
- player 2 went left on the d-pad and up on the stick
- a stick inside the dead zone moves nothing
- a held button is one hop, a second press another
- after the swap player 2 hops on the other button only
- the swap left player 1's bindings alone
- player 2 plugged in late, was pulled out once and came back
- a pressed button without pressure reads 1
- the rumble reaches player 1's motors and nobody else's
- the stand-in for the controller got the same request
- the rumble stops when its time is up
- what was recorded is what was played
- both recordings are still playing in their last frame
- player 2's square is drawn where it stands

## Uses

| Feature or property | Where in this example |
|---|---|
| [An action map](../features/action-map.md) | `Actions` at `src/lib.rs` line 145; `Action` at line 44; `Binding` at line 150 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 99 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 236; `GamepadButton` at line 152; `DeadZone` at line 157 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 172 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/lib.rs` line 94; `self_play` at line 161 |
| [Rumble](../features/rumble.md) | `GamepadRumbleRequest` at `src/lib.rs` line 234; `.rumble` at line 208 |
| [A second controller](../features/second-controller.md) | `Port` at `src/lib.rs` line 157 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 311 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 181 |
- **Engine types:** [`Action`](../reference.md#action),
  [`Actions`](../reference.md#actions), [`Binding`](../reference.md#binding),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Controllers`](../reference.md#controllers), [`DeadZone`](../reference.md#deadzone),
  [`Display`](../reference.md#display), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`, `ps2-pad`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/players/src/lib.rs`.

## See also

- Guide: [A second controller](../input.md#a-second-controller)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
