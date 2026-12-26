# `tweens`

Category: [Examples](README.md) › Time, display and debugging

## What it shows

Time helpers on one screen: sixteen easing curves side by side, a sequence, a delay, a
cooldown on a button, fixed steps, and stars placed by the seeded random number generator.

## Picture

![The example tweens on screen](../images/examples/tweens.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc tweens --run` |
| In a browser | `./x web tweens --run` |
| On a console | `./x ps2 tweens --release --run` |
| Its checks | `./x pc tweens --test`, `./x web tweens --test`, `./x ps2 tweens --release --test` |

## Controls

Cross, held: fire, twice a second at most. In a test and on a console Cross counts as held
for the first seconds.

## What it checks

21 checks in a run on a PC (`./x pc tweens --test`); the program prints each with `ok` or
`FAIL`:

- Time matches the frame count
- FixedUpdate ran once for every 40 ms of Time
- which is about one run for every 2 frames at 50 Hz, 2.4 at 60 Hz
- a repeating Timer beat once for every 250 ms
- all 16 quads are where their curves say
- the linear one by plain arithmetic, the quadratic one by its square
- a finished Tween<f32> holds its end exactly, and the bar took it
- the sequence is on the step the clock says, and loops
- the sprite's opacity follows its tween
- the title's colour is between gold and blue, as far as the clock says
- the cube is turned as far as its curve says
- holding the button fired a shot every half second, not more
- shots are removed when their tween finishes; one or two are in flight
- a shot in flight has two tweens at work: its place and its colour
- the delay ran out once
- twelve stars are where the seeded generator puts them on every platform
- and have popped up to full size
- the generator's numbers are the known ones
- Bevy's delayed command was carried out
- the bar is drawn at its full length
- everything is drawn

The source has 22 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 164 |
| [Several cameras and glides between them](../features/camera-blends.md) | `Ease` at `src/lib.rs` line 59 |
| [Fixed steps](../features/fixed-steps.md) | `FixedUpdate` at `src/lib.rs` line 172; `Fixed` at line 167 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 309 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 309; `GamepadButton` at line 313 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 290; `Camera3d` at line 285 |
| [Particles](../features/particles.md) | `Rng` at `src/lib.rs` line 362 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 191 |
| [Random numbers that repeat](../features/random-numbers.md) | `Rng` at `src/lib.rs` line 362 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 310 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 485 |
| [Sprite sheets and animation](../features/sprite-animation.md) | `Repeat` at `src/lib.rs` line 218 |
| [Sprites](../features/sprites.md) | `Sprite` at `src/lib.rs` line 273 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 181 |
| [Timers, delays and cooldowns](../features/timers.md) | `Delay` at `src/lib.rs` line 247; `Cooldown` at line 236; `Timer` at line 145 |
| [Tweens](../features/tweens.md) | `Tween` at `src/lib.rs` line 216; `Ease` at line 59; `Repeat` at line 218 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Cooldown`](../reference.md#cooldown), [`Delay`](../reference.md#delay),
  [`Display`](../reference.md#display), [`Ease`](../reference.md#ease),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Repeat`](../reference.md#repeat), [`Rng`](../reference.md#rng),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text),
  [`Tween`](../reference.md#tween). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/tweens/src/lib.rs`.

## See also

- Guide: [Time, tweens and random numbers](../time.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
