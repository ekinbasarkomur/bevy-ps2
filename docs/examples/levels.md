# `levels`

Category: [Examples](README.md) › Levels and worlds

## What it shows

Two levels switched back and forth behind a loading screen: unloading with memory and
video memory counted each time round, loading a part each frame, props placed at named
markers.

## Picture

![The example levels on screen](../images/examples/levels.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc levels --run` |
| In a browser | `./x web levels --run` |
| On a console | `./x ps2 levels --release --run` |
| Its checks | `./x pc levels --test`, `./x web levels --test`, `./x ps2 levels --release --test` |

## Controls

Cross: the other level. In a test and on a console a script switches twelve times first.

## What it checks

20 checks (`./x pc levels --test`); the program prints each with `ok` or `FAIL`:

- twelve levels came in, one after another
- the loading screen was up for several frames each time
- the bar grew part by part
- by hand: memory is back exactly after load, unload, load, three times
- by hand: video memory is back exactly every time, the first included
- memory in use is the same to the byte, three rounds running
- free video memory is the same on every visit
- the two levels take different amounts of video memory
- no entity is left behind by a level
- no mesh or scene is left behind by a level
- the character is put on the level's spawn point
- a template at every marker: two gems, four lanterns
- the copies share the template's meshes and textures
- an entity is found by its Blender name
- the level's collision came with it
- what was loaded before the first level is still there
- ids from before the first unload name nothing now
- ids of the first visit name nothing now
- the entities that still carry them are there, and harmless
- a sprite with an unloaded texture is not drawn

## Uses

- **Features:** [Switching and unloading levels](../features/levels.md), [A loading screen](../features/loading-screens.md), [Markers and templates](../features/markers-and-templates.md), [Spawn points](../features/spawn-points.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [`COL_<Name>` collections](../properties/COL.md), [`ColliderMarker`](../properties/ColliderMarker.md), [`LVL_<Name>` collections](../properties/LVL.md), [`PROP_<Name>` collections](../properties/PROP.md), [`PropSpawn`](../properties/PropSpawn.md), [`Rotate`](../properties/Rotate.md), [`SpawnPoint`](../properties/SpawnPoint.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Marker names: `<name>`, `<name>.001`, `<name>.002`](../properties/marker-names.md)
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Levels`](../reference.md#levels), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Sprite`](../reference.md#sprite),
  [`Text`](../reference.md#text), [`TextureId`](../reference.md#textureid). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** 8 files in `examples/levels/assets/`. The build converts them ([Assets and
  file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/levels/src/lib.rs`; `assets/` holds the levels and props of `scene` and `hopper`.

## See also

- Guide: [Levels and loading](../levels.md)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
