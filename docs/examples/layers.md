# `layers`

Category: [Examples](README.md) › Animation

## What it shows

Animation layers: five copies of one figure. The legs walk while a layer holds an aim on
the upper body; beside it walking alone, a layer at weight 0, the aim alone, and a breath
added on top.

## Picture

![The example layers on screen](../images/examples/layers.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc layers --run` |
| In a browser | `./x web layers --run` |
| On a console | `./x ps2 layers --release --run` |
| Its checks | `./x pc layers --test`, `./x web layers --test`, `./x ps2 layers --release --test` |

## Controls

Cross: ease the first copy's aim layer out, or in again. Square: the fifth copy's
breathing off or on.

## What it checks

8 checks (`./x pc layers --test`); the program prints each with `ok` or `FAIL`:

- the mask from "Torso" picked the torso, the head and the four arm bones
- the aim layer eased in and holds at weight 1
- the legs walk (more than 0.3 rad from rest)
- bones under the mask follow the layer's animation (1e-4)
- bones outside the mask follow the base (1e-4)
- a layer at weight 0 leaves the base exactly as it is
- the additive breath turns the torso up to 4 degrees, about its x axis only
- something was drawn

## Uses

- **Features:** [Animation layers](../features/animation-layers.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Bone names](../properties/bone-names.md), [Marker names: `<name>`, `<name>.001`, `<name>.002`](../properties/marker-names.md)
- **Engine types:** [`AnimationLayers`](../reference.md#animationlayers),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`BoneMask`](../reference.md#bonemask), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`LayerMode`](../reference.md#layermode), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/layers/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/layers/src/lib.rs`; `assets/characters/` holds the figure, made by
`make-assets.py`.

## See also

- Guide: [Layers: another animation on part of the
  body](../models.md#layers-another-animation-on-part-of-the-body)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
