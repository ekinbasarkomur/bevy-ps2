# `ledges`

Category: [Examples](README.md) › Collision and movement

## What it shows

Grab points and vaulting: a character walks along a row of blocks, vaults a fence and a
low block, grabs a high one, hangs and pulls itself up. The ledges found in the level are
drawn.

## Picture

![The example ledges on screen](../images/examples/ledges.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ledges --run` |
| In a browser | `./x web ledges --run` |
| On a console | `./x ps2 ledges --release --run` |
| Its checks | `./x pc ledges --test`, `./x web ledges --test`, `./x ps2 ledges --release --test` |

## Controls

Left stick or d-pad: walk. Cross: vault, grab, pull up. Square or Circle: let go. In a
test and on a console a script plays the first seconds.

## What it checks

11 checks (`./x pc ledges --test`); the program prints each with `ok` or `FAIL`:

- the fence has a ledge on each side, facing out of it
- the low and the high block have a ledge along their top edges
- the block under the roof has none (no room above it); the roof has its own
- it vaulted over the fence and onto the low block
- it grabbed the high block, pulled itself up and stood on top
- walking, it never went into the level
- it ended on the ground against the block under the roof, with nothing to do
- facing the fence from 0.6 m: a vault over it, landing on the far side
- facing away from it, or 2 m from it: nothing
- facing the high block: a grab, the feet hanging a radius out from the wall
- something was drawn

## Uses

- **Features:** [Debugging tools](../features/debug-tools.md), [Grab points and vaulting](../features/grab-points.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Climber`](../reference.md#climber),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`DebugDraw`](../reference.md#debugdraw), [`DebugPlugin`](../reference.md#debugplugin),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`LedgeMove`](../reference.md#ledgemove), [`LedgeRules`](../reference.md#ledgerules),
  [`Ledges`](../reference.md#ledges), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/ledges/src/lib.rs`.

## See also

- Guide: [Grab points and vaulting](../collision.md#2d-grab-points-and-vaulting)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
