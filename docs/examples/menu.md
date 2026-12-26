# `menu`

Category: [Examples](README.md) › UI

## What it shows

Which screen the game is on is a Bevy state: a title screen, an options screen, a game and
a pause screen, with the menus of `UiPlugin`.

## Picture

![The example menu on screen](../images/examples/menu.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc menu --run` |
| In a browser | `./x web menu --run` |
| On a console | `./x ps2 menu --release --run` |
| Its checks | `./x pc menu --test`, `./x web menu --test`, `./x ps2 menu --release --test` |

## Controls

D-pad or left stick: move and change values. Cross: choose. Triangle or Circle: back.
START: pause. In a test and on a console a recording plays the first seconds.

## What it checks

6 checks (`./x pc menu --test`); the program prints each with `ok` or `FAIL`:

- the script passed through every screen in order
- it ends on the title screen
- left and right changed the options
- a closed screen leaves nothing behind
- the cursor's line is marked
- quitting to the title screen ended the game

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 103 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 381 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 349; `GamepadButton` at line 358 |
| [Menus](../features/menus.md) | `Menu` at `src/lib.rs` line 196; `MenuItem` at line 178; `MenuStyle` at line 187; `MenuChosen` at line 313; `MenuChanged` at line 314; `MenuBack` at line 315 |
| [Pause](../features/pause.md) | `Paused` at `src/lib.rs` line 66 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 263 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `Recording` at `src/lib.rs` line 163; `self_play` at line 143 |
| [A second controller](../features/second-controller.md) | `Port` at `src/lib.rs` line 169 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 392 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 183 |
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`FrameStats`](../reference.md#framestats), [`Menu`](../reference.md#menu),
  [`MenuBack`](../reference.md#menuback), [`MenuChanged`](../reference.md#menuchanged),
  [`MenuChosen`](../reference.md#menuchosen), [`MenuItem`](../reference.md#menuitem),
  [`MenuStyle`](../reference.md#menustyle), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`Text`](../reference.md#text),
  [`UiPlugin`](../reference.md#uiplugin). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console since its menus moved to `UiPlugin`.

## Files

`examples/menu/src/lib.rs`.

## See also

- Guide: [A menu](../ui.md#1-a-menu)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
