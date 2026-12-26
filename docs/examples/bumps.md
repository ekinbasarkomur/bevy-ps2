# `bumps`

Category: [Examples](README.md) › Collision and movement

## What it shows

What touches what: a character that walks, climbs a kerb and a ramp and jumps a gap; a
trigger from the scene file that opens a door; coins taken by overlap; a watcher's line of
sight; a camera kept out of walls by rays.

## Picture

![The example bumps on screen](../images/examples/bumps.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bumps --run` |
| In a browser | `./x web bumps --run` |
| On a console | `./x ps2 bumps --release --run` |
| Its checks | `./x pc bumps --test`, `./x web bumps --test`, `./x ps2 bumps --release --test` |

## Controls

Left stick or d-pad: walk. Cross: jump. In a test and on a console a script plays the
first seconds.

## What it checks

19 checks (`./x pc bumps --test`); the program prints each with `ok` or `FAIL`:

- the Trigger property on an empty makes a box that is a trigger
- a Trigger with a mesh takes the mesh's size and is not drawn
- Layers and Mask properties set the trigger's layers
- walking onto the plate and off it sends one message each
- a message about a trigger names the trigger first
- the plate opened the door as the player reached it, and it is shut again
- the finish trigger was reached
- the three coins were taken by touching them
- the crowd touches itself but not the player
- the list of pairs holds the player in the finish, trigger first
- the watcher saw the player only once the door was open
- a ray finds the shut door: distance, point and direction
- with the door open the same ray goes through to the post
- a ray that is too short, or over the wall, meets nothing
- the camera came forward for the wall and never looked through one
- the kerb was climbed and left without a hop
- the ramp was walked up and the gap jumped
- a wall stops a walker and lets it slide along
- something was drawn

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `FollowCamera` at `src/lib.rs` line 116 |
| [Assets by name](../features/assets.md) | the file `assets/levels/LVL_Bumps.gltf` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 167 |
| [The character controller](../features/character-controller.md) | `Character` at `src/lib.rs` line 317; `.walk` at line 392 |
| [Colliders and layers](../features/colliders.md) | `Collider` at `src/lib.rs` line 323; `Shape` at line 683; `Overlaps` at line 457; `OverlapStarted` at line 458; `OverlapEnded` at line 459 |
| [Behaviour from custom properties](../features/custom-properties.md) | `Properties` at `src/lib.rs` line 464; `Rotate` at line 340 |
| [A camera that follows](../features/follow-camera.md) | `FollowCamera` at `src/lib.rs` line 116 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 368 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 370; `GamepadButton` at line 407 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 82; `.ground` at line 393 |
| [Materials](../features/materials.md) | `.double_sided` at `src/lib.rs` line 285 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 278; `Camera3d` at line 352 |
| [Characters moved by intent](../features/move-intent.md) | `Character` at `src/lib.rs` line 317 |
| [Rays](../features/rays.md) | `.ray` at `src/lib.rs` line 754 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 376 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 268 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 646 |
| [Spawn points](../features/spawn-points.md) | `SpawnPoint` at `src/lib.rs` line 311 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 361 |
| [Trigger zones](../features/triggers.md) | `"Trigger"` in `assets/levels/LVL_Bumps.gltf`; `OverlapStarted` at `src/lib.rs` line 458; `OverlapEnded` at line 459 |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Bumps.gltf` |
| [`Layers`](../properties/Layers.md) (property) | `"Layers"` in `assets/levels/LVL_Bumps.gltf` |
| [`Mask`](../properties/Mask.md) (property) | `"Mask"` in `assets/levels/LVL_Bumps.gltf` |
| [`SpawnPoint`](../properties/SpawnPoint.md) (property) | `"SpawnPoint"` in `assets/levels/LVL_Bumps.gltf` |
| [`Trigger`](../properties/Trigger.md) (property) | `"Trigger"` in `assets/levels/LVL_Bumps.gltf` |
| [Your own properties](../properties/your-own.md) (property) | `Properties` at `src/lib.rs` line 464 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character), [`ClearColor`](../reference.md#clearcolor),
  [`Collider`](../reference.md#collider), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`OverlapEnded`](../reference.md#overlapended),
  [`OverlapStarted`](../reference.md#overlapstarted),
  [`Overlaps`](../reference.md#overlaps), [`Properties`](../reference.md#properties),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`Scenes`](../reference.md#scenes), [`Shape`](../reference.md#shape),
  [`SpawnPoint`](../reference.md#spawnpoint), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/bumps/assets/`. The build converts them ([Assets and
  file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/bumps/src/lib.rs`; `assets/levels/` holds one scene file, written by hand, with
the two triggers.

## See also

- Guide: [Collision and movement](../collision.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
