# Kinds, spawners and the workflow example: what to measure on a console

None of this has run on a console. It compiles and links for one
(`./x ps2 workflow --release`).

| What | How | Why |
|---|---|---|
| `examples/workflow` runs and its 28 checks pass | `./x ps2 workflow --release --test` | The checks are the same as on a PC; the first run on real hardware |
| The time of the frame a level is settled in | The frame-time overlay, or `frame-log` over the frames around the level switch | Kinds are built and references looked up by name in one frame, after every object exists. Looking a name up goes over the scene's objects: for a level with hundreds of references this is a loop inside a loop |
| Memory while a level is settled | The heap high-water mark around the level switch | A copy's properties are merged into a new `Properties` for the prop's root; each kind's `setup` reads text fields from it. These are allocations at load time, not per frame |
| A spawner making many at once | `SpawnEvery` = 0 with a `SpawnCount` of 50 | One is made a frame; each loads nothing new once the prop is loaded, but spawns a scene |
| `Model` loading a file the level did not preload | A kind with `Model::prop` and no `with_prop` | The file is read from disc in the frame the first object of the kind appears: a hitch. Preloading with the level avoids it |
| A boned character through `Model::character` | A `CH_` file as a guard's figure | Only a prop has been spawned through `Model` so far |
