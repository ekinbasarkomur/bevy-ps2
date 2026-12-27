# Kinds, spawners and the workflow example: what to measure on a console

None of this has run on a console. It compiles and links for one
(`./x ps2 workflow --release`).

| What | How | Why |
|---|---|---|
| `examples/workflow` runs and its 38 checks pass | `./x ps2 workflow --release --test` | The checks are the same as on a PC; the first run on real hardware |
| The time of the frame a level is settled in | The frame-time overlay, or `frame-log` over the frames around the level switch | Kinds are built and references looked up by name in one frame, after every object exists. Looking a name up goes over the scene's objects: for a level with hundreds of references this is a loop inside a loop |
| Memory while a level is settled | The heap high-water mark around the level switch | A copy's properties are merged into a new `Properties` for the prop's root; each kind's `setup` reads text fields from it. These are allocations at load time, not per frame |
| Sounds named by properties | A level with `SoundOnHit` on twenty objects naming three files | Each file is read from disc once, in the frame the first object that names it is settled: how long that frame is, and whether the read should move to a loading screen |
| `FlashOnHit` from a property on an object with many meshes | A boned character of ten meshes with `FlashOnHit`, hit repeatedly | One `FlashOnHit` goes on each mesh, and each answers the hit by itself: the cost of the flash job with many of them |
| A spawner making many at once | `SpawnEvery` = 0 with a `SpawnCount` of 50 | One is made a frame; each loads nothing new once the prop is loaded, but spawns a scene |
| `Model` loading a file the level did not preload | A kind with `Model::prop` and no `with_prop` (or `Model::character` and no `scenes.load`) | The file is read from disc in the frame the first object of the kind appears: a hitch. Preloading with the level avoids it |
| Three boned guards animated at once | The frame time of `examples/workflow` with all three guards alive, and with `SpawnCount` raised to 20 | Each guard has its own bones and player: the cost of a frame grows with every bot. On a PC the three were only counted, not timed |
| A character read at startup, then spawned by a spawner | The frame a spawned guard appears in | The file is shared, but each copy's entities are made in that frame |
| A streamed prop with a copy's own values | A world of `Tiles` with a `PROP_` whose marker sets a field, walked towards and away | The values are applied each time a version of the prop arrives; only the unit test has done it |
