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
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 192 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 139; `SceneId` at line 76 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Pond.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Pond.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Gem.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Hopper.glb` |
| [Aim assist](../aim.md#aim-assist-1) | `FollowCamera` at `src/lib.rs` line 177 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Hopper.glb` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 142; `Sound` at line 196; `SoundId` at line 119 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 128 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 211; `Rotate` at line 376; `PropSpawn` at line 211 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Pond.glb` |
| [Your own properties](../blender-properties.md#your-own-properties) | `Properties` at `src/lib.rs` line 211 |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 177; `Swing` at line 179 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 93; `.walk` at line 235 |
| [Characters moved by intent](../characters/intent.md#characters-moved-by-intent) | `Character` at `src/lib.rs` line 93 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 409; `.ground` at line 236; `.push_out` at line 423 |
| [Frame counters](../debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 206 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 209; `GamepadButton` at line 250 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 222 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 157 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Pond.glb` |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Pond.glb` |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Camera3d` at `src/lib.rs` line 183 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 388 |
| [Fixed steps](../time.md#fixed-steps) | `Fixed` at `src/lib.rs` line 179 |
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

- Guide: [The character controller](../characters.md#the-character-controller)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
