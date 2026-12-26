# `hopper`

Category: [Examples](README.md) › Small complete games

## What it shows

**Pond Hop**: cross a pond on stepping stones and pick up five gems on the way. It is the
example to read for jumping on collision, spawn points, pick-ups placed in Blender and
starting a level again.

## Picture

![The example hopper on screen](../images/examples/hopper.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc hopper --run` |
| In a browser | `./x web hopper --run` |
| On a console | `./x ps2 hopper --release --run` |
| Its checks | `./x pc hopper --test`, `./x web hopper --test`, `./x ps2 hopper --release --test` |

## Controls

Left stick or d-pad: move. Cross: jump. START: start again. In a test and on a console a
script plays the first seconds.

## What it checks

12 checks (`./x pc hopper --test`); the program prints each with `ok` or `FAIL`:

- the level has its 19 objects
- the hopper started on the spawn point
- the level's collision came with it
- the bank is under the start, the water is not ground
- the far bank's wall pushes back
- a ledge within a step counts as floor
- the script jumps
- the script takes gems, and a taken gem is gone
- the hopper is out of the water
- Rotate properties arrived, on the level and inside the prop
- only the following camera is in use
- sky above the pond

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/lib.rs` line 177 |
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Hopper.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 128 |
| [The character controller](../features/character-controller.md) | `Character` at `src/lib.rs` line 93; `.walk` at line 235 |
| [Behaviour from custom properties](../features/custom-properties.md) | `Properties` at `src/lib.rs` line 211; `Rotate` at line 376; `PropSpawn` at line 211 |
| [Fixed steps](../features/fixed-steps.md) | `Fixed` at `src/lib.rs` line 179 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/lib.rs` line 177; `Swing` at line 179 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 206 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 209; `GamepadButton` at line 250 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 409; `.ground` at line 236; `.push_out` at line 423 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Camera3d` at `src/lib.rs` line 183 |
| [Characters moved by intent](../features/move-intent.md) | `Character` at `src/lib.rs` line 93 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 222 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 139; `SceneId` at line 76 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 388 |
| [Sound effects](../features/sound-effects.md) | `Audio` at `src/lib.rs` line 142; `Sound` at line 196; `SoundId` at line 119 |
| [Spawn points](../features/spawn-points.md) | `SpawnPoint` at `src/lib.rs` line 157 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 192 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Hopper.glb` |
| [`COL_<Name>` collections](../properties/COL.md) (property) | the file `assets/collision/COL_Pond.glb` |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Pond.glb` |
| [`PROP_<Name>` collections](../properties/PROP.md) (property) | the file `assets/props/PROP_Gem.glb` |
| [`PropSpawn`](../properties/PropSpawn.md) (property) | `"PropSpawn"` in `assets/levels/LVL_Pond.glb` |
| [`Rotate`](../properties/Rotate.md) (property) | `"Rotate"` in `assets/levels/LVL_Pond.glb` |
| [`SpawnPoint`](../properties/SpawnPoint.md) (property) | `"SpawnPoint"` in `assets/levels/LVL_Pond.glb` |
| [Your own properties](../properties/your-own.md) (property) | `Properties` at `src/lib.rs` line 211 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`Camera3d`](../reference.md#camera3d), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Meshes`](../reference.md#meshes),
  [`PropSpawn`](../reference.md#propspawn), [`Properties`](../reference.md#properties),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Swing`](../reference.md#swing), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 4 files in `examples/hopper/assets/`, exported from `art/Pond.blend` ([From
  Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2. Not run there again since its player moved to the engine's
`Character`.

## Files

`examples/hopper/src/lib.rs`; `assets/` holds the pond, its collision, the hopper and the
gem; `art/Pond.blend` is the source.

## See also

- Guide: [The character controller](../collision.md#5-the-character-controller)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
