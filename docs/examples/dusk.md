# `dusk`

Category: [Examples](README.md) › Effects and lighting

## What it shows

A walled yard at dusk from Blender: light baked into the level's vertex colours, two
coloured suns and a sky-and-ground ambient on what moves, blob shadows on the floor under
it, and a sky.

## Picture

![The example dusk on screen](../images/examples/dusk.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc dusk --run` |
| In a browser | `./x web dusk --run` |
| On a console | `./x ps2 dusk --release --run` |
| Its checks | `./x pc dusk --test`, `./x web dusk --test`, `./x ps2 dusk --release --test` |

## Controls

None: it runs by itself: the ball circles the yard on its own.

## What it checks

23 checks in a run on a PC (`./x pc dusk --test`); the program prints each with `ok` or
`FAIL`:

- the yard is drawn
- the level's collision came with it
- the level's two suns arrived
- one sun is warm and one is cool
- the warm sun has Blender's colour and full strength
- the cool sun is blue and weaker
- a white ball is orange on the side of the warm sun
- and blue on the side of the cool sun
- the top of the ball is lit by the sky
- a painted colour arrives unchanged
- the lamp's pool of light is painted on the paving
- far from the lamp the paving is dusk blue
- the sky glows at the horizon
- and turns to night above it
- a row of sky is one colour from side to side
- two things have a shadow
- the ball is over the paving
- the ball's way leads over the platform
- the ball is over the platform
- the ball's shadow darkened the paving under it
- the shadow lies on the platform when the ball is over it
- a shadow keeps its colour's balance: it only darkens
- paving that nothing passes over is the same picture both times

The source has 24 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](../features/assets.md) | the file `assets/collision/COL_Yard.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 96 |
| [Blob shadows](../features/blob-shadows.md) | `BlobShadow` at `src/lib.rs` line 125 |
| [Coloured lights for what moves](../features/coloured-lights.md) | `Ambient` at `src/lib.rs` line 100; `Sun` at line 189 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 184 |
| [Files on the development machine](../features/host-files.md) | `fs` at `src/lib.rs` line 413 |
| [Level collision from Blender](../features/level-collision.md) | `.ground` at `src/lib.rs` line 152 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 124; `Camera3d` at line 188 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 110; `SceneId` at line 64 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 80 |
| [A sky](../features/sky.md) | `Sky` at `src/lib.rs` line 98 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 137 |
| [`COL_<Name>` collections](../properties/COL.md) (property) | the file `assets/collision/COL_Yard.glb` |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Yard.glb` |
| [`SpawnPoint`](../properties/SpawnPoint.md) (property) | `"SpawnPoint"` in `assets/levels/LVL_Yard.glb` |
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`BlobShadow`](../reference.md#blobshadow), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Sky`](../reference.md#sky), [`Sun`](../reference.md#sun),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/dusk/assets/`, exported from `art/Yard.blend` ([From
  Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/dusk/src/lib.rs`; `assets/` holds the yard and its collision; `art/Yard.blend`
is the source.

## See also

- Guide: [Light, shadows and sky](../lighting.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
