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

| Feature or property | Where in this example |
|---|---|
| [Mixing and cross-fading animations](../features/animation-blends.md) | `AnimationBlend` at `src/lib.rs` line 300 |
| [Animation events](../features/animation-events.md) | `AnimationEvents` at `src/lib.rs` line 301; `AnimationEvent` at line 440 |
| [Animations from Blender](../features/animations.md) | `AnimationPlayer` at `src/lib.rs` line 334; `.animation` at line 295 |
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Lumen.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 186 |
| [Billboards](../features/billboards.md) | `Billboard` at `src/lib.rs` line 241 |
| [Things attached to bones](../features/bone-attachments.md) | `BoneAttachment` at `src/lib.rs` line 310 |
| [Bones and skins](../features/bones.md) | `Skin` at `src/lib.rs` line 427 |
| [Display options: PAL, NTSC and 16:9](../features/display-options.md) | `DisplaySettings` at `src/lib.rs` line 182 |
| [A clock that steps one TV frame](../features/frame-clock.md) | `Clock` at `src/lib.rs` line 183 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 409 |
| [Many copies of one mesh](../features/instances.md) | `Instances` at `src/lib.rs` line 228; `.repeated` at line 493 |
| [Level of detail by distance](../features/lod.md) | `Lod` at `src/lib.rs` line 422; `lods_from_names` at line 191 |
| [Markers and templates](../features/markers-and-templates.md) | `.spawn_prop` at `src/lib.rs` line 286 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 109; `Camera3d` at line 215 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 357 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 210; `SceneId` at line 108 |
| [World to screen and screen to world](../features/screen-points.md) | `.world_to_screen` at `src/lib.rs` line 397; `View` at line 396 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 173 |
| [Sprite sheets and animation](../features/sprite-animation.md) | `SpriteSheet` at `src/lib.rs` line 272; `SpriteAnimation` at line 275 |
| [Sprites](../features/sprites.md) | `TextureId` at `src/lib.rs` line 197 |
| [Tile maps](../features/tile-maps.md) | `SpriteSheet` at `src/lib.rs` line 272 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Lumen.glb` |
| [`Event.<animation>.<name>`](../properties/Event.md) (property) | `"Event.` in `assets/characters/CH_Lumen.glb` |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../properties/LOD-names.md) (property) | `"_LOD` at `src/lib.rs` line 776; `lods_from_names` at line 191 |
| [`LodDistance`](../properties/LodDistance.md) (property) | `"LodDistance"` in `assets/props/PROP_Rock.glb` |
| [`PROP_<Name>` collections](../properties/PROP.md) (property) | the file `assets/props/PROP_Crate.glb` |
| [Animation names: the names of NLA tracks](../properties/animation-names.md) (property) | `.animation` at `src/lib.rs` line 295 |
| [Bone names](../properties/bone-names.md) (property) | `BoneAttachment` at `src/lib.rs` line 310 |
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
