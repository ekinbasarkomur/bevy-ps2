# `scene`

Category: [Examples](README.md) › Small complete games

## What it shows

**Hamlet**: a small place to walk around in, laid out the way a Blender game is: a level,
an animated character, a flag on bones, collision and custom properties. It is the starter
that `./x new` copies.

## Picture

![The example scene on screen](../images/examples/scene.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc scene --run` |
| In a browser | `./x web scene --run` |
| On a console | `./x ps2 scene --release --run` |
| Its checks | `./x pc scene --test`, `./x web scene --test`, `./x ps2 scene --release --test` |

## Controls

Left stick or d-pad: walk.

## What it checks

18 checks (`./x pc scene --test`); the program prints each with `ok` or `FAIL`:

- the level has its 17 objects
- the player starts on the spawn point
- the windmill's Rotate property turns it
- a lantern appears at each PropSpawn
- the props' animation plays
- a ColliderMarker object is not drawn
- the level's collision came with it
- the ground is under the player
- the hut's wall pushes back
- the pond's block pushes back
- open lawn does not push
- the flag's cloth hangs on four bones
- the bones bend the cloth
- the cloth keeps moving
- the character's parts follow the player
- the character has Idle and Walk, and idles
- sky above the scene
- the lawn is green

They run once, 40 frames in, and then the program ends.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/lib.rs` line 144 |
| [Animations from Blender](../features/animations.md) | `AnimationPlayer` at `src/lib.rs` line 156; `.animation` at line 163 |
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Walker.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 68 |
| [Bones and skins](../features/bones.md) | `Skin` at `src/lib.rs` line 255 |
| [The character controller](../features/character-controller.md) | `Character` at `src/lib.rs` line 124; `.walk` at line 222 |
| [Behaviour from custom properties](../features/custom-properties.md) | `Rotate` at `src/lib.rs` line 253; `ColliderMarker` at line 254; `PropSpawn` at line 156 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/lib.rs` line 144 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 246 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 175; `GamepadButton` at line 196 |
| [Level collision from Blender](../features/level-collision.md) | `.ground` at `src/lib.rs` line 332; `.push_out` at line 334 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 250; `Camera3d` at line 106 |
| [Characters moved by intent](../features/move-intent.md) | `Character` at `src/lib.rs` line 124 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 78; `SceneId` at line 53 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 266 |
| [Spawn points](../features/spawn-points.md) | `SpawnPoint` at `src/lib.rs` line 105 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 93 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Walker.glb` |
| [`COL_<Name>` collections](../properties/COL.md) (property) | the file `assets/collision/COL_Hamlet.glb` |
| [`ColliderMarker`](../properties/ColliderMarker.md) (property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Hamlet.glb` |
| [`PROP_<Name>` collections](../properties/PROP.md) (property) | the file `assets/props/PROP_Flag.glb` |
| [`PropSpawn`](../properties/PropSpawn.md) (property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [`Rotate`](../properties/Rotate.md) (property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [`SpawnPoint`](../properties/SpawnPoint.md) (property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [Animation names: the names of NLA tracks](../properties/animation-names.md) (property) | `.animation` at `src/lib.rs` line 163 |
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`Character`](../reference.md#character),
  [`ClearColor`](../reference.md#clearcolor),
  [`ColliderMarker`](../reference.md#collidermarker), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FollowCamera`](../reference.md#followcamera),
  [`FrameStats`](../reference.md#framestats), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`PropSpawn`](../reference.md#propspawn),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Skin`](../reference.md#skin), [`SpawnPoint`](../reference.md#spawnpoint),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 5 files in `examples/scene/assets/`, exported from `art/Hamlet.blend` ([From
  Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2. Not run there again since its player moved to the engine's
`Character`.

## Files

`examples/scene/src/lib.rs`; `assets/` holds the level, its collision, the character and
two props; `art/Hamlet.blend` is the source.

## See also

- Guide: [Your first game](../first-game.md), [Behaviour: custom
  properties](../BLENDER.md#behaviour-custom-properties)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
