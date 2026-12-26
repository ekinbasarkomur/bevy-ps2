# `display`

Category: [Examples](README.md) › Time, display and debugging

## What it shows

Display options: a clock that steps one TV frame per update, so a bar is at the same place
in every run, and a switch from 4:3 to 16:9 with a cube that stays square and a disc that
stays round on the TV.

## Picture

![The example display on screen](../images/examples/display.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc display --run` |
| In a browser | `./x web display --run` |
| On a console | `./x ps2 display --release --run` |
| Its checks | `./x pc display --test`, `./x web display --test`, `./x ps2 display --release --test` |

## Controls

None: it runs by itself.

## What it checks

16 checks in a run on a PC (`./x pc display --test`); the program prints each with `ok` or
`FAIL`:

- the cube's face is where the view says it is at 4:3
- the cube's face is square on the TV at 4:3
- the disc is as wide as its squeeze says, and as high as ever at 4:3
- the game starts at 4:3
- the game got the clock it asked for
- picture is identical to the reference at 4:3
- the cube's face is where the view says it is at 16:9
- the cube's face is square on the TV at 16:9
- the disc is as wide as its squeeze says, and as high as ever at 16:9
- at 16:9 the face is three quarters as wide in the frame buffer, and as high
- picture is identical to the reference at 16:9
- one update for every frame shown
- time has moved one TV frame per update, exactly
- FixedUpdate ran once per update after the first
- after a second of frames the bar is exactly where the sum puts it
- a second moves the bar by its speed, at 50 Hz and at 60 Hz

The source has 12 `.check(` calls: some run more than once, or only on some platforms.

`PS2_REGION=ntsc ./x pc display --test` runs the same checks at 60 Hz.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 85 |
| [Display options: PAL, NTSC and 16:9](../features/display-options.md) | `DisplaySettings` at `src/lib.rs` line 81; `Region` at line 193; `Aspect` at line 163 |
| [Fixed steps](../features/fixed-steps.md) | `FixedUpdate` at `src/lib.rs` line 95; `Fixed` at line 245 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 82 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 241 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 107; `Camera3d` at line 103; `Light` at line 88 |
| [Panels, bars and icons](../features/panels-and-bars.md) | `Bar` at `src/lib.rs` line 55 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 115 |
| [World to screen and screen to world](../features/screen-points.md) | `.world_to_screen` at `src/lib.rs` line 267; `View` at line 243 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 74 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 134 |
- **Engine types:** [`Aspect`](../reference.md#aspect),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Light`](../reference.md#light),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Region`](../reference.md#region),
  [`Text`](../reference.md#text), [`View`](../reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/display/src/lib.rs`.

## See also

- Guide: [Display options](../display.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
