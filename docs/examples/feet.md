# `feet`

Category: [Examples](README.md) › Animation

## What it shows

Feet on the ground: a character on stairs and a slope, each foot put on the floor under
it, the hips lowered and the knees bending forwards.

## Picture

![The example feet on screen](../images/examples/feet.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc feet --run` |
| In a browser | `./x web feet --run` |
| On a console | `./x ps2 feet --release --run` |
| Its checks | `./x pc feet --test`, `./x web feet --test`, `./x ps2 feet --release --test` |

## Controls

Left stick: walk. Cross: march on the spot, or stand. Triangle: feet on the ground on and
off. In a test and on a console a script plays the first seconds.

## What it checks

11 checks (`./x pc feet --test`); the program prints each with `ok` or `FAIL`:

- every bone named was found
- both feet are placed
- across the slope, both soles on the floor (within 3 cm)
- the character stands on the second step
- one foot on each of two steps: the right one lowered a step
- on the stairs, both soles on the floor (within 3 cm)
- the hips come down by a step
- both knees bend forwards
- marching on the way, both feet were placed
- the character is drawn
- the sky is in the top corner

## Uses

- **Features:** [Feet on the ground](../features/foot-ik.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Bone names](../properties/bone-names.md), [Marker names: `<name>`, `<name>.001`, `<name>.002`](../properties/marker-names.md)
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FootIk`](../reference.md#footik),
  [`FrameStats`](../reference.md#framestats), [`Leg`](../reference.md#leg),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/feet/assets/`, made by `make-assets.py` (run it again to
  change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/feet/src/lib.rs`; `assets/characters/` holds the figure, made by `make-assets.py`.

## See also

- Guide: [Feet on the ground](../models.md#7-feet-on-the-ground)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
