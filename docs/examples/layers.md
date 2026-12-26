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

| Feature or property | Where in this example |
|---|---|
| [Animation layers](../features/animation-layers.md) | `AnimationLayers` at `src/lib.rs` line 129; `BoneMask` at line 50; `LayerMode` at line 188 |
| [Animations from Blender](../features/animations.md) | `AnimationPlayer` at `src/lib.rs` line 162; `.animation` at line 170 |
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Layered.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 100 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 197 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 198; `GamepadButton` at line 209 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 117; `Camera3d` at line 136 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 201 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 111; `SceneId` at line 74 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 337 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 146 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Layered.glb` |
| [Animation names: the names of NLA tracks](../properties/animation-names.md) (property) | `.animation` at `src/lib.rs` line 170 |
| [Bone names](../properties/bone-names.md) (property) | `BoneMask` at `src/lib.rs` line 50; `.entity_named` at line 258 |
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
