# `extras`

Category: [Examples](README.md) › 3D and models

## What it shows

More for models: a field of crates that is one entity, pictures that face the camera, a
rock that changes to coarser meshes at 12 and 24 metres, a fish that mixes and cross-fades
its animations with its tail's beats counted, and a box riding on its fin.

## Picture

![The example extras on screen](../images/examples/extras.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc extras --run` |
| In a browser | `./x web extras --run` |
| On a console | `./x ps2 extras --release --run` |
| Its checks | `./x pc extras --test`, `./x web extras --test`, `./x ps2 extras --release --test` |

## Controls

None: it runs by itself: a script of nine seconds.

## What it checks

19 checks (`./x pc extras --test`); the program prints each with `ok` or `FAIL`:

- 500 copies were drawn from one entity, and as one mesh
- every card faces the camera all the way round
- a billboard behind a mesh is hidden by it
- a soft billboard is mixed with what is behind it
- an upright billboard is as much shorter seen from above as the camera's slope
- a billboard shows a sprite animation's frames
- seven billboards are drawn
- 120 crates are drawn from one entity
- the rock's coarser meshes come from its objects' names
- the mesh is swapped at the distances from Blender
- each way once, without flicker
- a coarser mesh is fewer triangles drawn
- half and half bends less than swimming and more than idling
- the two animations are kept in step
- a cross-fade ends with the new animation playing alone
- events from Blender and from code are sent once each time
- the events from Blender are in the file
- the box follows the fin
- the scene is in the picture

## Uses

- **Features:** [Mixing and cross-fading animations](../features/animation-blends.md), [Animation events](../features/animation-events.md), [Billboards](../features/billboards.md), [Things attached to bones](../features/bone-attachments.md), [Bones and skins](../features/bones.md), [A clock that steps one TV frame](../features/frame-clock.md), [Many copies of one mesh](../features/instances.md), [Level of detail by distance](../features/lod.md), [Sprite sheets and animation](../features/sprite-animation.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [`Event.<animation>.<name>`](../properties/Event.md), [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../properties/LOD-names.md), [`LodDistance`](../properties/LodDistance.md), [`PROP_<Name>` collections](../properties/PROP.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Bone names](../properties/bone-names.md)
- **Engine types:** [`AnimationBlend`](../reference.md#animationblend),
  [`AnimationEvent`](../reference.md#animationevent),
  [`AnimationEvents`](../reference.md#animationevents),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`Billboard`](../reference.md#billboard),
  [`BoneAttachment`](../reference.md#boneattachment),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Instances`](../reference.md#instances),
  [`Lod`](../reference.md#lod), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Skin`](../reference.md#skin),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteSheet`](../reference.md#spritesheet), [`TextureId`](../reference.md#textureid),
  [`View`](../reference.md#view). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/extras/assets/`, exported from `art/Extras.blend`
  ([From Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/extras/src/lib.rs`; `assets/` holds the fish, the rock and the crate;
`art/Extras.blend` is the source.

## See also

- Guide: [More for models](../models.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
