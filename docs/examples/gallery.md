# `gallery`

Category: [Examples](README.md) › 3D and models

## What it shows

Five props made in Blender, shown one at a time on a turning stand: vertex colours, a
texture, several materials, see-through glass and a cut-out.

## Picture

![The example gallery on screen](../images/examples/gallery.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc gallery --run` |
| In a browser | `./x web gallery --run` |
| On a console | `./x ps2 gallery --release --run` |
| Its checks | `./x pc gallery --test`, `./x web gallery --test`, `./x ps2 gallery --release --test` |

## Controls

D-pad left and right, or L1 and R1: the previous and the next prop. Cross: stop and start
the turning. Left stick: turn it by hand. In a test and on a console a script plays the
first seconds.

## What it checks

12 checks (`./x pc gallery --test`); the program prints each with `ok` or `FAIL`:

- five props are loaded
- the stand is where the level's custom property says
- one prop is on show, on the stand
- the script went all the way round
- the stand turns the prop
- a prop that is taken away leaves nothing behind
- a prop with more triangles puts more on screen
- the crate has its texture
- the lamp's glass is see-through
- the fern is cut out of its texture and seen from both sides
- the buoy's animation plays
- the prop is in the picture, in front of the wall

## Uses

- **Features:** [Animations from Blender](../features/animations.md), [Behaviour from custom properties](../features/custom-properties.md), [Materials](../features/materials.md), [Scenes from Blender](../features/scenes-from-blender.md)
- **Properties:** [`LVL_<Name>` collections](../properties/LVL.md), [`PROP_<Name>` collections](../properties/PROP.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Your own properties](../properties/your-own.md)
- **Engine types:** [`AlphaMode`](../reference.md#alphamode),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 6 files in `examples/gallery/assets/`, exported from `art/Gallery.blend`
  ([From Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/gallery/src/lib.rs`; `assets/` holds the five props and the level with the
stand; `art/Gallery.blend` is the source.

## See also

- Guide: [Materials](../BLENDER.md#materials)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
