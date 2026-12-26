# `rally`

Category: [Examples](README.md) › Small complete games

## What it shows

**Pebble Rally**: three laps of a circuit against three computer drivers. The level, its
collision, the props and the cars come from Blender.

## Picture

![The example rally on screen](../images/examples/rally.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc rally --run` |
| In a browser | `./x web rally --run` |
| On a console | `./x ps2 rally --release --run` |
| Its checks | `./x pc rally --test`, `./x web rally --test`, `./x ps2 rally --release --test` |

## Controls

Cross or d-pad up: accelerate. Square, Circle or d-pad down: brake and reverse. Left stick
or d-pad: steer. START: start the race again.

## What it checks

7 checks in a run on a PC (`./x pc rally --test`); the program prints each with `ok` or
`FAIL`:

- four cars are on the grid
- the race has started
- the computer cars are racing
- the computer cars keep to the road
- the better driver is ahead
- the player's car waits for the player
- the scene is being drawn

The source has 8 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Car.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 99 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 92 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 531 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 267; `GamepadButton` at line 275 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 407; `Camera3d` at line 211; `Light` at line 101 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 141; `SceneId` at line 134 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 544 |
| [Sound effects](../features/sound-effects.md) | `Audio` at `src/lib.rs` line 251; `Sound` at line 253; `SoundId` at line 75; `Voice` at line 79 |
| [Sweeps: things that move](../features/sweeps.md) | `.nearest` at `src/car.rs` line 131 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 223 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Car.glb` |
| [`COL_<Name>` collections](../properties/COL.md) (property) | the file `assets/collision/COL_Circuit.glb` |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Circuit.glb` |
| [`PROP_<Name>` collections](../properties/PROP.md) (property) | the file `assets/props/PROP_PostRed.glb` |
| [`PropSpawn`](../properties/PropSpawn.md) (property) | `"PropSpawn"` in `assets/levels/LVL_Circuit.glb` |
| [`Rotate`](../properties/Rotate.md) (property) | `"Rotate"` in `assets/levels/LVL_Circuit.glb` |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Light`](../reference.md#light),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Text`](../reference.md#text),
  [`Voice`](../reference.md#voice). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 7 files in `examples/rally/assets/`, exported from `art/Circuit.blend`
  ([From Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/rally/src/lib.rs` (the scene, the race rules, the camera, the display, the
sounds), `track.rs` and `car.rs` beside it; `assets/` holds the circuit, its collision,
the car and four props; `art/Circuit.blend` is the source.

## See also

- Guide: [From Blender to the PS2](../BLENDER.md#the-layout)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
