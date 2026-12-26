# Fades between screens

Category: [Features](README.md) › UI and text

## What it is

The whole screen fades to a colour and back. At the moment it is covered the engine
sends a message, and the game swaps what is behind: a state, a level. Nobody sees the
change.

## Turn it on

Add [`UiPlugin`](../reference.md#uiplugin) beside `Ps2Plugin`; it adds the
[`Fade`](../reference.md#fade) resource. The fade's sprite and its small texture exist
only once a fade has started.

## Smallest example

```rust
use bevy_ps2::{Fade, FadeCovered, FadeFinished};

fn leave_title(mut fade: ResMut<Fade>) {
    fade.start(Color(0, 0, 0), 0.5);      // half a second to black, half a second back
}

fn swap(mut covered: MessageReader<FadeCovered>, mut next: ResMut<NextState<Screen>>) {
    if covered.read().next().is_some() {
        next.set(Screen::Game);           // nobody sees the change
    }
}
```

## Settings and defaults

There are no defaults: every call takes its colour and its time.

| Call | Default | What it is |
|---|---|---|
| `start(color, seconds)` | | Out in `seconds`, [`FadeCovered`](../reference.md#fadecovered), back in `seconds`, [`FadeFinished`](../reference.md#fadefinished) |
| `cover(color, seconds)` | | Fades out and stays covered |
| `uncover(seconds)` | | Clears the screen after `cover`, when the game is ready |
| `active()`, `covered()` | `false` | From the start of a fade to its end; while nothing of the game can be seen |
| `opacity()` | 0 | 0 to 255 |
| `Fade::Z` | 1000 | The fade's `translation.z`: what must show over it needs a higher one |

## Blender properties

None: this is set in code.

## Example program

- [`screens`](../examples/screens.md): going into the game and back to the title screen
  fades to a colour and back.
- [`gleamway`](../examples/gleamway.md): a level change behind a fade, with a loading
  screen in front of it.

## Used in

Every example in which `Fade`, `FadeCovered` or `FadeFinished` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Fade` at `examples/gleamway/src/demo.rs` line 533; `FadeCovered` at `examples/gleamway/src/lib.rs` line 670 |  |
| [`screens`](../examples/screens.md) | `Fade` at `examples/screens/src/lib.rs` line 620; `FadeCovered` at line 700; `FadeFinished` at line 701 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- While it runs: one blended sprite the size of the screen, showing an 8 by 8 white
  texture taken from video memory the first time a fade starts.
- It runs on real time, so it works while the game's clock is paused. The time the
  covered frames took is not counted.
- A plain colour only: no wipes, no cross-fade between two pictures.
- The engine does not stop the controller during a fade: a game usually ignores it
  while `active()`.

## Guide and reference

- Guide: [Menus, HUDs and screens: 4. A fade between screens](../ui.md#4-a-fade-between-screens)
- Reference: [`Fade`](../reference.md#fade), [`FadeCovered`](../reference.md#fadecovered),
  [`FadeFinished`](../reference.md#fadefinished)
- Related features: [A loading screen](loading-screens.md),
  [Switching and unloading levels](levels.md), [Pause](pause.md)
