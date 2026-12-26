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

- **Features:** [Behaviour from custom properties](../features/custom-properties.md), [A window on the PC build](../features/pc-window.md), [Scenes from Blender](../features/scenes-from-blender.md), [Vector maths on VU0](../features/vu0-maths.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [`COL_<Name>` collections](../properties/COL.md), [`LVL_<Name>` collections](../properties/LVL.md), [`PROP_<Name>` collections](../properties/PROP.md), [`PropSpawn`](../properties/PropSpawn.md), [`Rotate`](../properties/Rotate.md), [Your own properties](../properties/your-own.md)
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
