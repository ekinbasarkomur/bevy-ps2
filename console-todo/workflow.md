# Kinds, spawners and the workflow example

`workflow` ran on a PAL console on 27 December 2026: 38 of 38 checks. Its times were not
taken.

| What | How | Why |
|---|---|---|
| The frame a level is settled in | The overlay, or `frame-log` over the frames around the level switch | Kinds are built and references looked up by name in one frame. Looking a name up goes over the scene's objects: with hundreds of references a loop inside a loop |
| Memory while a level is settled | The heap high-water mark around the level switch | A copy's properties are merged into a new `Properties` for the prop's root; each kind's `setup` reads text fields from it |
| Sounds named by properties | A level with `SoundOnHit` on twenty objects naming three files | Each file is read once, in the frame the first object that names it is settled: how long is it, should the read move to a loading screen? |
| `FlashOnHit` on an object with many meshes | A boned character of ten meshes, hit repeatedly | One `FlashOnHit` goes on each mesh, and each answers the hit by itself |
| A spawner making many at once | `SpawnEvery` = 0 with a `SpawnCount` of 50 | One is made a frame; each spawns a scene |
| `Model` loading a file the level did not preload | A kind with `Model::prop` and no `with_prop` (or `Model::character` and no `scenes.load`) | The file is read in the frame the first object of the kind appears: a hitch |
| Three boned guards animated at once | `examples/workflow` with all three alive, and with `SpawnCount` raised to 20 | Each guard has its own bones and player |
| A spawned guard's first frame | The frame it appears in | The file is shared, but each copy's entities are made in that frame |
| A streamed prop with a copy's own values | A world of `Tiles` with a `PROP_` whose marker sets a field, walked towards and away | The values are applied each time a version of the prop arrives; only a unit test has done it |
