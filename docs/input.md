# Input

The controller in port 1 is a Bevy `Gamepad`: `Ps2Plugin` reads it at the start of every
frame and feeds Bevy's own input systems, so game code is ordinary Bevy.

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
    if gamepad.pressed(GamepadButton::RightTrigger) { /* R1 is held */ }
}
```

- `pressed(button)` is true while a button is held, `just_pressed` only in the frame it
  goes down, `just_released` in the frame it comes up.
- `left_stick()`, `right_stick()` and `dpad()` give a `Vec2`; `get(GamepadAxis::LeftStickX)`
  gives one axis as `Option<f32>`.
- The entity appears when a controller is plugged in and goes when it is pulled out, so
  always go through the query; never keep the entity.
- On a console the controller is switched to analog mode and locked there when it is
  plugged in, so the sticks work without the player pressing ANALOG.

## Buttons

| PS2 controller | Bevy `GamepadButton` | Keyboard, in a browser and in the PC's window | Standard gamepad in a browser |
|---|---|---|---|
| ✕ | `South` | Z | button 0 (A / ✕) |
| ○ | `East` | X | button 1 (B / ○) |
| □ | `West` | C | button 2 (X / □) |
| △ | `North` | V | button 3 (Y / △) |
| L1 | `LeftTrigger` | Q | button 4 |
| R1 | `RightTrigger` | E | button 5 |
| L2 | `LeftTrigger2` | | button 6 |
| R2 | `RightTrigger2` | | button 7 |
| SELECT | `Select` | right Shift | button 8 |
| START | `Start` | Enter | button 9 |
| L3 (left stick pressed) | `LeftThumb` | | button 10 |
| R3 (right stick pressed) | `RightThumb` | | button 11 |
| D-pad up, down, left, right | `DPadUp`, `DPadDown`, `DPadLeft`, `DPadRight` | arrow keys, or W S A D | buttons 12 to 15 |
| Left stick | `GamepadAxis::LeftStickX`, `LeftStickY` | | axes 0 and 1 |
| Right stick | `GamepadAxis::RightStickX`, `RightStickY` | | axes 2 and 3 |

Stick axes run from −1 to 1 with up and right positive (the console reports down as
positive; the plugin turns it over).

The keys are the same in a browser and in the window of the PC build
(`./x pc <game> --run`); a test keeps the two tables equal. They are named by where they
are on the keyboard, not by what is printed on them, so W A S D is that block of keys
on any layout. In the window, Escape ends the game.

The keyboard has no sticks, and L2, R2, L3 and R3 have no key. A game that should be
playable without a gamepad must accept the d-pad wherever it accepts the left stick, as
the snippet above and every example do.

## The three platforms

| | Where the input comes from |
|---|---|
| PS2 | Controller port 1, through the console's own pad drivers |
| Web | `web/index.html` turns the keyboard, and a gamepad with the "standard" layout if one is connected, into the same button bits every frame |
| PC, in a window (`--run`) | The window turns the keyboard into the same button bits every frame, by the same path as the web page: the controller is always "plugged in", with its sticks at rest. A gamepad is not read yet |
| PC, in a test or a plain build | Nothing: no controller is ever connected there. That is what the tests rely on |

Because the test runners have no controller, a game's checks must not need one. The examples deal with that in one of two ways: the checks run before anything
depends on input, or a short script stands in for the player for the first seconds (see
[Testing a game](testing.md#checks-for-games-that-need-a-player)).

## Not there yet

Rumble, pressure-sensitive buttons, a second controller, the multitap and a gamepad in
the PC build's window are on the [roadmap](ROADMAP.md). The lower-level crate `ps2-pad` can open port 2 (`Pad::open(1)`),
but the plugin only presents port 1.

## Without Bevy

`ps2-pad` works on its own, as `examples/gamepad` shows:

```rust
ps2_pad::init().unwrap();
let pad = ps2_pad::Pad::open(0).unwrap();
if let Some(input) = pad.read() {
    if input.buttons.pressed(ps2_pad::Buttons::CROSS) { /* … */ }
    let (x, y) = input.left;      // −128..127, down and right positive
}
```
