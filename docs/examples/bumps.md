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

- **Features:** [The character controller](../features/character-controller.md), [Colliders and layers](../features/colliders.md), [Level collision from Blender](../features/level-collision.md), [Rays](../features/rays.md), [Trigger zones](../features/triggers.md)
- **Properties:** [`LVL_<Name>` collections](../properties/LVL.md), [`Layers`](../properties/Layers.md), [`Mask`](../properties/Mask.md), [`SpawnPoint`](../properties/SpawnPoint.md), [`Trigger`](../properties/Trigger.md), [Your own properties](../properties/your-own.md)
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
