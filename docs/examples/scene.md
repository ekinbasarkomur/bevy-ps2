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
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 93 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 78; `SceneId` at line 53 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Hamlet.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Hamlet.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Flag.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [Aim assist](../aim.md#aim-assist-1) | `FollowCamera` at `src/lib.rs` line 144 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 156; `.animation` at line 163 |
| [Bones and skins](../animation/bones.md#bones-and-skins) | `Skin` at `src/lib.rs` line 255 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 163 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Walker.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 68 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Rotate` at `src/lib.rs` line 253; `ColliderMarker` at line 254; `PropSpawn` at line 156 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Hamlet.glb` |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 144 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 124; `.walk` at line 222 |
| [Characters moved by intent](../characters/intent.md#characters-moved-by-intent) | `Character` at `src/lib.rs` line 124 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.ground` at `src/lib.rs` line 332; `.push_out` at line 334 |
| [The `ColliderMarker` property](../collision.md#the-collidermarker-property) | `"ColliderMarker"` in `assets/levels/LVL_Hamlet.glb` |
| [Frame counters](../debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 246 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 175; `GamepadButton` at line 196 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 105 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Hamlet.glb` |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Hamlet.glb` |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 250; `Camera3d` at line 106 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 266 |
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
  properties](../blender-properties.md#behaviour-from-custom-properties)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
