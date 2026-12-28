# Levels of detail

A thing far from the camera covers few pixels, and nobody can see how many triangles it
is made of. A **level of detail** is a second, coarser version of a model (fewer
triangles, a smaller [texture](glossary.md)) that is drawn instead of the fine one from
some distance on. The PlayStation 2 needs this more than most machines: it draws a whole
scene in about the triangles of one modern statue, and it has under 1 MB of video memory
for all its textures in 3D.

![Four urns in a row up close, with seven columns of numbers and seven texture squares under them](images/lod/urns-near.png)
*`lod-props` up close: four urns that were the same 4,032 triangles in the file. The
converter made each into something else, by the settings it carries. The squares at the
bottom are the textures of the seven versions it wrote.*

## In this chapter

1. [The settings at a glance](#the-settings-at-a-glance): every name, in two tables.
2. [Level of detail by distance](#level-of-detail-by-distance): how the engine switches
   (the `Lod` component, the one-line system `lods_from_names`), and coarser versions
   made by hand in Blender (the [`_LOD` names](#name_lod1-_lod2-_lod3-object-names) and
   the [`LodDistance`](#the-loddistance-property) and [`LodHide`](#the-lodhide-property)
   properties).
3. [Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail): the converter makes the
   versions while the game is built, by the file `assets/lod.toml`.
4. [The converter's settings as Blender properties](lod/automatic.md#the-converters-settings-as-blender-properties):
   the same settings on one object, one short section each.
5. The examples: [`auto-lod`](lod/examples.md#the-auto-lod-example),
   [`lod-props`](lod/examples.md#the-lod-props-example) and
   [`lod`](lod/examples.md#the-lod-example).
6. [Related chapters](#related-chapters).

## The settings at a glance

There are two groups of names, and they are read at different times.

**Read by the game while it runs** (they are in the game's files):

| Name | Where you write it | What it is | Default |
|---|---|---|---|
| [`<name>_LOD1`, `_LOD2`, `_LOD3`](#name_lod1-_lod2-_lod3-object-names) | the name of an object in Blender | This object is a coarser version of the object `<name>` | none: the object is always drawn as it is |
| [`LodDistance`](#the-loddistance-property) | custom property of a `_LOD` object | From how many metres that version is shown | 20, 40, 60 for `_LOD1`, `_LOD2`, `_LOD3`, and 20 more for each after |
| `Lod::new(mesh).then(mesh, distance)` | Rust | The same thing made in code: any number of coarser meshes | no `Lod`: one mesh always |
| `Lod::hysteresis` | Rust | How far past a distance the switch happens, as a share of it | 0.1 |
| `lods_from_names` | Rust, one line | The system that turns the `_LOD` names of every spawned scene into `Lod`s | not added: every version is drawn |

**Read by the converter while the game is built** (they never reach the game). Each has
the same name in the file `assets/lod.toml` and as a custom property of an object in
Blender:

| Setting | What it is | Default |
|---|---|---|
| [`LodTopTriangles`](lod/automatic.md#the-lodtoptriangles-property) | The top version's triangle budget, per object. A number above 1 is a count; up to 1.0 it is a share of the source (`0.5`: half). `0`: no limit | 2,000; 1,000 for `characters/`; 4,000 for `levels/` |
| [`LodTopTexture`](lod/automatic.md#the-lodtoptexture-property) | The top version's texture: its longer side at most this (a power of two). `0`: the converter's largest (256) | 0 |
| [`LodLevels`](lod/automatic.md#the-lodlevels-property) | How many coarser versions after the top one: 0, 1, 2, 3 | 0 (none) |
| [`LodTriangles`](lod/automatic.md#the-lodtriangles-property) | Each coarser version's triangles: a share of the top version (up to 1.0) or a count | `[0.25]`, then a quarter of the one before |
| [`LodTextures`](lod/automatic.md#the-lodtextures-property) | Each coarser version's texture side. `0`: the top version's texture itself | half the one before: 128, 64, 32, ... |
| [`LodColours`](lod/automatic.md#the-lodcolours-property) | Each coarser version's texture colours, at most 255 | `[255]`, then the same |
| [`LodDistances`](lod/automatic.md#the-loddistances-property) | From how far away, in metres, each coarser version is shown | `[15]`, then twice the one before: 30, 60, ... |
| [`NoAutoLod`](lod/automatic.md#the-noautolod-property) | On: nothing automatic for this object, neither the top version nor the others | off |

The "top version" is the object itself, the one seen up close. A "coarser version" is
one of the `_LOD` objects.

## Level of detail by distance

**Why:** the vector unit (the part of the console that works out where each corner of a
triangle falls on the screen) spends the same time on a triangle whether it covers a
thousand pixels or one. A rock of 320 triangles that is 30 metres away costs as much as
the same rock at your feet, and shows nothing for it. With a level of detail the far
rock is 20 triangles.

**How:** an entity with a `Mesh3d` (a mesh that is drawn) gets a second component beside
it, [`Lod`](reference.md#lod). The `Lod` holds a list of meshes, the finest first, and
for each coarser one the distance in metres from which it is shown. Every frame the
engine measures how far the entity is from the camera and puts the right mesh into the
`Mesh3d`. The colour and the material stay. The texture stays too, unless the versions have
textures of their own, as the converter's automatic ones do: then it changes with the mesh.

![The same four urns far away, small on the ground; the line at the top says 43 M, LEVELS 2, PLAIN 1](images/lod/urns-far.png)
*`lod-props` at its far end, 44 metres: the second urn is drawn with its 37-triangle
version and the third with its 149-triangle one. At this size nobody can tell.*

### The smallest use: one line

The usual way needs one line of Rust, because the coarser meshes come from the model's
file. In Blender (or from the converter, see
[Automatic levels of detail](lod/automatic.md#automatic-levels-of-detail)) the file holds objects named
after each other:

```text
Statue            the mesh seen up close
Statue_LOD1       LodDistance = 8      shown from 8 m
Statue_LOD2       LodDistance = 16     shown from 16 m
Statue_LOD3       LodDistance = 30     shown from 30 m
```

The game adds the system
[`lods_from_names`](reference.md#lods_from_names) and spawns the model as it would
spawn any other.

From `examples/auto-lod/src/lib.rs`, lines 84-100:

```rust
fn main() {
    println!("auto-lod");
    App::new()
        // The frame clock: the slide is the same frame by frame on every machine.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Seen>()
        .add_systems(Startup, setup)
        // Every scene spawned gets its `Lod`s from the names of its objects.
        .add_systems(Update, (slide, lods_from_names, hud))
        .add_systems(First, (note, checks).chain())
        .run();
}
```

From `examples/auto-lod/src/lib.rs`, lines 124-133:

```rust
    let model = scenes
        .spawn_prop(
            "Statue",
            Transform::IDENTITY,
            &mut commands,
            &mut display,
            &mut meshes,
        )
        .unwrap();
    commands.entity(model).insert(Slider);
```

What happens, in order:

1. `Ps2Plugin` does **not** add `lods_from_names`: a game that has no `_LOD` objects
   carries no code for them. The game adds it to `Update`, here beside its own systems.
2. In `Startup`, `spawn_prop("Statue", ...)` loads `assets/props/PROP_Statue.glb` (as the
   build converted it) and spawns one entity per object: `Statue`, `Statue_LOD1`,
   `Statue_LOD2`, `Statue_LOD3`, and the column's three. At this moment all seven are
   drawn, one on top of another.
3. In the first `Update` after that, `lods_from_names` sees the new scene (it looks for
   an `AnimationPlayer` that was just added: every spawned scene has one on its root)
   and calls `Scenes::apply_lods` for it.
4. `apply_lods` gives the entity of `Statue` a `Lod` with four meshes, and takes the
   `Mesh3d` away from the three `_LOD` entities. Those entities stay (they keep their
   name, their `Transform` and their `Properties`), but they are no longer drawn.
5. From then on, late in every frame, the engine sets the `Mesh3d` of `Statue` to the
   mesh for its distance.

This is the engine's own code for step 4. It is the best picture of what a `Lod` is,
because it builds one exactly as you would in your own code.

From `crates/bevy_ps2/src/scene.rs`, lines 1812-1857:

```rust
            let finest = data.part(&data.meshes[object.meshes.start]);
            let mut lod = crate::Lod::new(finest.mesh);
            // ...
            for level in 1..=crate::lod::MOST_VERSIONS {
                let name = format!("{}_LOD{level}", object.name);
                let Some(coarser) = self.object_named(player.scene, &name) else {
                    break;
                };
                // ...
                let distance = other
                    .properties
                    .iter()
                    .find_map(|(name, value)| match value {
                        Value::Number(metres) if name == "LodDistance" => Some(*metres),
                        _ => None,
                    })
                    .unwrap_or(20.0 * level as f32);
                let part = data.part(&data.meshes[other.meshes.start]);
                lod = lod.then(part.mesh, distance);
                textures.push(part.texture);
                if let Some(coarser) = player.entity(coarser) {
                    commands.entity(coarser).remove::<Mesh3d>();
                }
            }
            if textures.iter().any(|texture| *texture != finest.texture) {
            // ...
            let hide = object
                .properties
                .iter()
                .find_map(|(name, value)| match value {
                    Value::Number(metres) if name == "LodHide" => Some(*metres),
                    _ => None,
                });
            // ...
            if let Some(hide) = hide {
                lod = lod.hide_beyond(hide);
            }
            if lod.levels().len() > 1 || hide.is_some() {
                commands.entity(entity).insert(lod);
                made += 1;
```

- `Lod::new(mesh)` starts with the finest mesh.
- The loop asks for `<name>_LOD1`, then `_LOD2`, `_LOD3` and so on (up to `_LOD31`,
  `MOST_VERSIONS`), and **stops at the first one that is missing**: a `Rock_LOD2` without a `Rock_LOD1` is never used.
- The distance is the `_LOD` object's `LodDistance` if that is a number; otherwise 20
  metres times the level (20, 40, 60, 80, ...).
- `.then(mesh, distance)` adds the next coarser mesh.
- `textures` collects each version's own texture, so that a smaller one can be shown with a
  coarser mesh.
- A [`LodHide`](#the-lodhide-property) property on the finest object becomes `hide_beyond`:
  past that distance nothing is drawn.
- The `Lod` is only inserted when at least one coarser mesh was found, or a `LodHide`.

### A `Lod` in your own code

When the meshes do not come from a scene file (you built them in code, or you want to
choose them yourself), spawn the `Lod` beside the `Mesh3d`. `examples/lod` does it for a
pillar of six meshes, each a little lower than the one before:

From `examples/lod/src/lib.rs`, lines 118-129:

```rust
    // The pillar: six meshes, each a little lower than the one before, all in memory.
    let finest = meshes.add(Mesh::cuboid(Vec3::new(1.0, 6.0, 1.0)));
    let mut lod = Lod::new(finest);
    for (n, distance) in PILLAR_STEPS.iter().enumerate() {
        let mesh = meshes.add(Mesh::cuboid(Vec3::new(1.0, 5.0 - n as f32 * 0.5, 1.0)));
        lod = lod.then(mesh, *distance);
    }
    commands.spawn((
        Pillar,
        Mesh3d::new(finest, Color(120, 120, 200)),
        lod.hide_beyond(PILLAR_HIDE),
        Transform::from_translation(PILLAR + Vec3::Y * 3.0),
```

- `PILLAR_STEPS` is `[25.0, 40.0, 60.0, 85.0, 115.0]`: the distances in metres at which the
  five coarser meshes take over.
- `meshes.add(..)` answers a mesh number (`MeshId`), and `.then(mesh, distance)` adds it to
  the list. There is no limit to their number.
- `.hide_beyond(PILLAR_HIDE)`: past 160 m the pillar is not drawn at all.

Compared with the engine's code above, the only difference is where the meshes and the
distances come from. No system needs to be added for this: the engine starts choosing
meshes when the first `Lod` appears, and costs nothing before.

Reading a `Lod` is the same however it was made. `auto-lod` shows on screen which
version of the statue is drawn and how many triangles it has:

From `examples/auto-lod/src/lib.rs`, lines 178-182:

```rust
    let level = lod.level();
    let triangles = meshes
        .get(lod.levels()[level].0)
        .map_or(0, |mesh| mesh.triangle_count());
    text.text = format!("STATUE VERSION {level}  {triangles} TRIANGLES  {distance:.0} M");
```

`level()` is the version showing now (0 is the finest); `levels()` is the list of
`(mesh, distance)` pairs, finest first.

### No flicker at the edge

If the switch happened exactly at the distance, a thing standing right there would
flicker between two meshes. So the switch to a coarser mesh happens a little **beyond**
the distance, and the switch back a little **inside** it. This is the whole rule:

From `crates/bevy_ps2/src/lod.rs`, lines 151-160:

```rust
pub(crate) fn level_at(starts: &[f32], current: usize, distance: f32, hysteresis: f32) -> usize {
    let mut level = current.min(starts.len().saturating_sub(1));
    while level + 1 < starts.len() && distance >= starts[level + 1] * (1.0 + hysteresis) {
        level += 1;
    }
    while level > 0 && distance < starts[level] * (1.0 - hysteresis) {
        level -= 1;
    }
    level
}
```

`starts` are the distances, `current` is the version showing now. `hysteresis` is a
public field of the `Lod`, 0.1 unless you change it: with a distance of 20 m the mesh
becomes coarser from 22 m on and finer again inside 18 m. A jump across two distances
goes all the way at once (both loops are loops).

```text
going away      fine ──────────────────────┐ coarse ───────────▶
                                        22 m
coming back     fine ◀────────┐ coarse ─────────────────────────
                           18 m
                0 m          18    20    22                 40 m
```

The example `extras` checks exactly these numbers for its rock, whose two coarser
versions were made by hand in Blender with `LodDistance` 12 and 24:

From `examples/extras/src/lib.rs`, lines 746-752:

```rust
    // The rock: `LodDistance` 12 and 24 in Blender, switched 10% past and inside.
    let level_ok = |&(distance, level): &(f32, usize)| match distance {
        d if d < 10.8 => level == 0,
        d if (13.2..21.6).contains(&d) => level == 1,
        d if d >= 26.4 => level == 2,
        _ => true,
    };
```

Inside 10.8 m (12 less a tenth) it must be the fine rock; between 13.2 m (12 plus a
tenth) and 21.6 m the first coarser one; from 26.4 m the second. In the bands between,
either is right: it depends on which way the rock is moving.

### Made by hand in Blender

A coarser version of an object is another object in the same collection, with the same
name and `_LOD1`, `_LOD2` and so on after it:

| Object | Custom property | Shown |
|---|---|---|
| `Rock` | | up close |
| `Rock_LOD1` | `LodDistance` = 12.0 | from 12 m |
| `Rock_LOD2` | `LodDistance` = 24.0 | from 24 m |

![The Custom Properties panel of an object named Rock_LOD1, with LodDistance 12.000](images/blender/properties-lod.png)
*The first coarser version of `Rock`, with the distance it is shown from.*

The steps:

1. Copy the fine object and name the copy `<name>_LOD1`. A Decimate modifier on the
   copy is a quick way to make it coarser (the exporter applies modifiers). Halving the
   triangles each step is too little to matter: a quarter is a good step.
2. Leave the copy at the same place as the fine one, with the same parent.
3. Keep one material per object, and the same one on all of them: unwrap the coarser meshes
   onto the fine object's texture. (A version whose material has another texture, a smaller
   one for example, shows that one.)
4. Give the copy a custom property `LodDistance` (Object Properties → Custom Properties
   → New; the exporter's Include → Custom Properties must be on, as for every
   property). Without one the distances are 20, 40 and 60 metres.
5. Export as usual ([From Blender to the
   PS2](BLENDER.md#setting-up-the-exporters-step-by-step)).

The file format is unchanged: the `_LOD` objects are ordinary objects, and a game that
does not add `lods_from_names` draws all of them. `extras` loads such a file,
`assets/props/PROP_Rock.glb`, made in `examples/extras/art/Extras.blend`: `Rock` (320
triangles), `Rock_LOD1` (80) and `Rock_LOD2` (20).

From `examples/extras/src/lib.rs`, lines 280-288:

```rust
    // Level of detail: the rock's three objects become one entity with a `Lod`.
    let eye = eye_at(ROUND_SECONDS).translation;
    script.rock_from = Vec3::new(9.0, 0.7, 5.0);
    script.rock_along = ((script.rock_from - eye) * Vec3::new(1.0, 0.0, 1.0)).normalize();
    let place = Transform::from_translation(script.rock_from);
    let rock = scenes
        .spawn_prop("Rock", place, &mut commands, &mut display, &mut meshes)
        .unwrap();
    commands.entity(rock).insert(Slider);
```

You need not make them by hand at all: [the converter makes
them](lod/automatic.md#automatic-levels-of-detail). And you can mix: a version made by hand always wins
over an automatic one ([Versions made by hand](lod/automatic.md#versions-made-by-hand)).

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Lod::new(finest)` | | Starts with the mesh shown up close |
| `.then(mesh, distance)` | none | A coarser mesh, shown from `distance` metres on; as many as you like, in rising order |
| `.hide_beyond(distance)` | never hidden | Past this distance nothing is drawn |
| `.textures(&[..])` | the `Mesh3d`'s texture stays | A texture for each mesh, finest first; call it after the last `.then` |
| `hysteresis` | 0.1 | How far past a distance the switch happens, as a share of it |
| `levels()` | | The meshes with their distances, finest first |
| `level()` | 0 | The mesh showing now; 0 is the finest, `levels().len()` means hidden |
| `LodDistance` on `_LOD1`, `_LOD2`, `_LOD3`, ... | 20, 40, 60, ... m | The distance of a version named in Blender |
| `FrameStats::lod_reduced` | | How many entities are showing a coarser mesh this frame |

Good to know:

- The distance is from the camera **of the frame before** to the entity's origin (the
  point Blender shows as the object's orange dot), not to its nearest side.
- By name it works for objects with one material each. An object of several materials
  is left as it is: all its versions are drawn.
- It does not combine with [`Instances`](models/billboards-and-copies.md#many-copies-of-one-mesh), and it is
  not for boned meshes.
- The coarsest step can be a [`Billboard`](models/billboards-and-copies.md#billboards) (a flat picture that
  faces the camera) instead of a mesh, but that swap is yours to write: there is no
  automatic one.
- How levels of detail sit inside the load, spawn and draw distances of a large world is
  on its own page: [Distances](distances.md#big-things-always-drawn-in-fewer-triangles).

### Try changing

Each row was made on a copy of the example and run (`./x pc <example> --release --test`).
"Checks" names the checks that then fail; put a change back with
`git checkout examples/<name>`.

| Change | What you see | What the checks report |
|---|---|---|
| `lod-props`, `src/lib.rs`: take `lods_from_names` out of `.add_systems(Update, (slide, lods_from_names, hud))` (and out of the `use` line) | Nothing looks wrong, and that is the trap. The urns look the same, but the top line stays at `LEVELS 0   PLAIN 0`: every version is drawn all the time, one on top of another. 7,082 triangles are drawn at every distance, instead of 6,747 up close and 5,735 far away | "UrnLevels goes through its three versions ...", "UrnPlain changes to its one coarser version and back ..." and "no _LOD object is drawn by itself ..." fail; 9 pass |
| `auto-lod`, `src/lib.rs`: the same | The same: the models look right, every version is drawn, and the line at the top stays empty, because no entity has a `Lod` to read | all 9 fail: every one of them reads the `Lod`s or what `note` wrote down from them |
| `lod-props`, `src/lib.rs`: `const REACH: f32 = 40.0;` → `20.0` | The urns turn back at 24 m. `UrnLevels` reaches its first coarser version and never its second, which needs 33 m (30 m and a tenth): the top line never says `LEVELS 2` | only "UrnLevels goes through its three versions by distance, each way once" fails |
| `auto-lod`, `make-assets.py`: `Column_LOD1`'s `"LodDistance": 10.0` → `5.0`, run the script | The column is coarse from the first frame and stays so: it is about 5.5 m from the camera at its nearest, the switch to coarser needs 5.5 m and the switch back 4.5 m. Its 3,840 triangles are never drawn | "the column keeps its versions made by hand and gets one automatic version" and "the column's version follows its distance, each way once" fail |
| `auto-lod`, `make-assets.py`: take `, "extras": {"LodDistance": 10.0}` off `Column_LOD1`, run the script | `Column_LOD1` gets the default 20 m, the same distance as `Column_LOD2`. The version made by hand is never shown: the column jumps from 3,840 triangles straight to 38 at 22 m, and straight back | "the column keeps its versions made by hand and gets one automatic version" and "the column's version follows its distance, each way once" fail |
| `auto-lod`, `make-assets.py`: name the object `Column_lod1` (small letters), run the script | `Column_lod1` is no longer a version of `Column` but an object of its own, drawn on top of it all the time. The converter now treats `Column` as any other model: it cuts it to 2,000 triangles and makes `Column_LOD1` (500) and `Column_LOD2` (20) itself. It also makes three versions of `Column_lod1`: 11 objects in the file instead of 7 | "the column keeps its versions made by hand and gets one automatic version" fails; 8 pass |
| `lod-props`, `make-assets.py`: give `UrnLevels` falling distances, `"LodDistances": [30.0, 10.0]`, run the script | The converter writes the distances as given, without a word. In the game `UrnLevels` never shows its first coarser version: it jumps from 599 triangles to 37 at 33 m and, coming back, keeps the 37 until 9 m (`level_at` in `crates/bevy_ps2/src/lod.rs`) | "LodLevels: UrnLevels has two coarser versions ..." and "UrnLevels goes through its three versions ..." fail |
| `auto-lod`, `assets/lod.toml`: `LodLevels = 3` → `5` | The build makes `Statue_LOD4` (10 triangles, 16x16, from 60 m) and `Statue_LOD5` (4 triangles, 8x8, from 120 m) as well. They are two more steps of the same `Lod` | "the statue has a top version and three automatic ones, at their targets and distances" fails: it expects four versions. 8 pass, "no _LOD object is drawn by itself" among them |

![The four urns at 23 metres, looking as usual; the line at the top says LEVELS 0, PLAIN 0](images/lod/urns-without-system.png)
*`lod-props` without `lods_from_names`: the urns at 23 metres look as they should, and
only the top line (`LEVELS 0   PLAIN 0`) gives it away. Every version of every urn is
being drawn: 7,082 triangles.*

### Common mistakes

- **Everything looks right but nothing gets cheaper:**
  `lods_from_names` is not added, so every version is drawn on top of the others. Add
  it to `Update` (or call `Scenes::apply_lods` yourself after spawning).
- **`Rock_LOD2` is never shown:** there is no `Rock_LOD1`. The levels must follow on;
  the engine stops at the first one that is missing.
- **A coarser version is never shown, or two are skipped at once:** the distances do
  not rise. Give `_LOD1` the smallest distance and the last version the largest. Two versions
  with the same distance (easy to do by leaving one `LodDistance` out: the default is
  20, 40, 60) hide the first of them.
- **`Rock_lod1` is drawn all the time:** the name must be exactly
  `_LOD` in capitals and then a number from 1 on (`coarser_name` in
  `crates/bevy_ps2/src/lod.rs`). `_LOD0` and `_LODx` are ordinary objects to the engine.
- **The coarser version has the wrong colours:** it is drawn with the fine object's colour
  and settings, and with the texture of its own material. Unwrap it onto that texture.
- **An object with two materials never changes:** by name, only objects with one
  material get a `Lod`. Split it into two objects, or build the `Lod`s in code.

### Used in

Every example in which `Lod` or `lods_from_names` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Lod` at `examples/auto-lod/src/lib.rs` line 156; `lods_from_names` at line 97 | Switches a statue through four versions and a column through three, and reads `level()` and `levels()` for the line on screen and for the checks |
| [`city`](city.md#the-city-example) | `Lod` at `examples/city/src/measure.rs` line 183; `lods_from_names` at `examples/city/src/lib.rs` line 184 | The city's blocks get their coarser versions by name; the tour reads the `Lod`s for its checks |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Lod` at `examples/extras/src/lib.rs` line 422; `lods_from_names` at line 191 | A rock with two versions made by hand in Blender slides away; the checks hold the switches to 12 and 24 m, 10% past and inside |
| [`lod`](lod/examples.md#the-lod-example) | `Lod` at `examples/lod/src/lib.rs` line 120 | A pillar made in code: six meshes and `hide_beyond` |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Lod` at `examples/lod-props/src/lib.rs` line 319; `lods_from_names` at line 177 | Two of four urns get a `Lod` (three versions and two); the other two have no coarser version and so no `Lod` |

### What it costs

- Console status: **passed on a console**, in `lod` and `auto-lod` (27 December 2026).
- The choosing is a job that is enlisted when the first `Lod` appears: a game without a
  `Lod` pays nothing. With one, each `Lod` costs one distance and a comparison a frame;
  a mesh is written into the `Mesh3d` only when it changes.
- Only the mesh is swapped, and the texture where the versions have their own; the colour
  and the other settings stay the fine object's.
- Every version's mesh is in memory the whole time, whichever is drawn.

### `<name>_LOD1`, `_LOD2`, `_LOD3` object names

#### What it does

An object named after another one with `_LOD1`, `_LOD2`, `_LOD3` (and so on, up to `_LOD31`)
at the end is a coarser version of it, shown instead from further away. `Rock_LOD1` belongs to `Rock`.
The steps are in [Made by hand in Blender](#made-by-hand-in-blender).

#### Where to put it in Blender

It is the name of a **mesh object** (double-click it in the Outliner), in the same
collection as the fine object, at the same place and with the same parent.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)
*Objects in their collections in the Outliner: the coarser versions go beside the fine
object, in its collection.*

#### Value and default

| | |
|---|---|
| Value | The fine object's exact name, then `_LOD` and a number from 1, with no gap; up to 31 |
| Default | No such objects: the object is always drawn as it is. The distance of each version is its [`LodDistance`](#the-loddistance-property) property |

#### What it becomes in the game

A level of the [`Lod`](reference.md#lod) on the fine object's entity, once the game
runs [`lods_from_names`](reference.md#lods_from_names). The `_LOD` objects' entities
stay but are no longer drawn.

#### Example

In `examples/extras/assets/props/PROP_Rock.glb`, made by hand in Blender:

```text
Rock
Rock_LOD1         LodDistance = 12.0
Rock_LOD2         LodDistance = 24.0
```

In `auto-lod` a script writes the file, and names a version made by hand the same way.

From `examples/auto-lod/make-assets.py`, lines 157-166:

```python
    nodes = [
        {"name": "Statue", "mesh": 0},
        {
            "name": "Column",
            "mesh": 1,
            "translation": [1.6, 0.0, 0.0],
            "extras": {"LodLevels": 2, "LodTriangles": [0.25, 0.01], "LodDistances": [10.0, 20.0]},
        },
        {"name": "Column_LOD1", "mesh": 2, "translation": [1.6, 0.0, 0.0], "extras": {"LodDistance": 10.0}},
    ]
```

#### The same from code

A name is only a way to say which meshes belong together. In code you say it directly,
with `Lod::new(fine).then(coarser, distance)`: see
[A `Lod` in your own code](#a-lod-in-your-own-code). The one line that makes the names
work is the system in the game's `App`:

From `examples/extras/src/lib.rs`, lines 190-191:

```rust
        // Every scene spawned gets its `Lod`s from the names of its objects.
        .add_systems(Update, (direct, lods_from_names))
```

#### What the converter and the loader do

- **Build:** `tools/gltf2scene.py` writes a `_LOD` object as any other object; its
  `coarser_name` only uses the name to know that the object is a version made by hand
  (so `automatic_lods` leaves it and its fine object alone).
- **Load:** `parse` in `crates/bevy_ps2/src/scene.rs` reads it as any other object.
- **Spawn:** it becomes an entity with a `Mesh3d`, like any other.
- **The frame after the spawn:** `lods_from_names` calls `Scenes::apply_lods`, which
  looks each `<name>_LOD<k>` up by name (`coarser_name` in
  `crates/bevy_ps2/src/lod.rs` decides what counts), builds the `Lod` and removes the
  `Mesh3d` of the `_LOD` entities.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `auto-lod`: name `Column_LOD1` `Column_lod1` | `Column_lod1` is no longer a version of `Column` but an object of its own, drawn on top of it all the time. The converter now treats `Column` as any other model: it cuts it to 2,000 triangles and makes `Column_LOD1` (500) and `Column_LOD2` (20) itself. It also makes three versions of `Column_lod1`: 11 objects in the file instead of 7 | "the column keeps its versions made by hand and gets one automatic version" fails; 8 pass |
| `auto-lod`: `Column_LOD1` named `Column_LOD2`, and the column's `LodLevels` 0, so that the converter fills no gap | `Column` never changes and `Column_LOD2` is drawn on top of it all the time: `apply_lods` (`crates/bevy_ps2/src/scene.rs`) stops at the first missing level | 6 passed, 3 failed: the two about the column and "no _LOD object is drawn by itself" |
| `Rock_LOD4` beside `_LOD1` to `_LOD3` | `Rock_LOD4` is the fourth coarser version, shown from its `LodDistance` or 80 m on (`MOST_VERSIONS` in `crates/bevy_ps2/src/lod.rs` is 31) | `auto-lod` with `LodLevels = 5`: "no _LOD object is drawn by itself" passes; only the check that counts the statue's versions fails |
| `auto-lod`: `Column_LOD1` moved 3 metres to the side and 1 up | It is still found (by name alone) and its mesh is drawn at the **fine** object's place: only the mesh is taken from it (`apply_lods`) | All 9 pass |

#### Common mistakes

See [the feature's list](#common-mistakes): small letters in `_lod1`, a missing level,
several materials.

#### Used in

Every example in which `"_LOD` or `lods_from_names` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `"_LOD` at `examples/auto-lod/src/lib.rs` line 291; `lods_from_names` at line 97 | `Column_LOD1` is made by hand in its script; the converter adds `Column_LOD2` and the statue's three. A check makes sure no `_LOD` object is drawn by itself |
| [`city`](city.md#the-city-example) | `"_LOD` at `examples/city/make-city.py` line 351; `lods_from_names` at `examples/city/src/lib.rs` line 184 | Its script writes the towers in three versions; the converter makes the blocks' |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `"_LOD` at `examples/extras/src/lib.rs` line 776; `lods_from_names` at line 191 | `Rock`, `Rock_LOD1` and `Rock_LOD2` made by hand in Blender; the same check |
| [`fields`](tiles/examples.md#the-fields-example) | `"_LOD` at `examples/fields/make-assets.py` line 267 | Its script writes a beacon in three files, `PROP_Beacon` to `_LOD2`, for the tiles to choose from |
| [`lod`](lod/examples.md#the-lod-example) | `"_LOD` at `examples/lod/make-assets.py` line 42 | The tower's versions as files of their own, `PROP_Tower` to `PROP_Tower_LOD3` |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `"_LOD` at `examples/lod-props/src/lib.rs` line 192; `lods_from_names` at line 177 | Splits each object's name at `_LOD` to know which urn and which version it is |

#### Limits and messages

- `_LOD1` to `_LOD31` are used. The converter says so when it makes more:
  `note: object 'X': the engine's Lod reads up to _LOD31 from names; the versions after it
  are drawn as objects of their own`
- The mesh is swapped, and its texture if the versions have their own. An object with several materials is left as it is. Not for
  boned meshes.

### The `LodDistance` property

#### What it does

Says from how far away a coarser version of an object is shown. It goes on the coarser
version, the object named `<name>_LOD1`, `_LOD2` and so on, not on the fine one.

#### Where to put it in Blender

On a **mesh object named [`<name>_LOD1` to `_LOD3`](#name_lod1-_lod2-_lod3-object-names)**:
Object Properties → Custom Properties → New, type Float (the screenshot is under
[Made by hand in Blender](#made-by-hand-in-blender)). The converter writes it by itself
on the versions it makes, from [`LodDistances`](lod/automatic.md#the-loddistances-property).

#### Value and default

| | |
|---|---|
| Value | A number (Float or Int): metres from the camera to the object's origin |
| Default | 20 for `_LOD1`, 40 for `_LOD2`, 60 for `_LOD3`, and 20 more for each after |

#### What it becomes in the game

A distance of the [`Lod`](reference.md#lod) on the fine object's entity. Unlike the
converter's `Lod...` settings it is read while the game runs, and it is in the `_LOD`
entity's `Properties`, so a game can read it too.

#### Example

```text
Column_LOD1       LodDistance = 10.0
```

set by the last line of the script quoted [above](#example) (`"extras":
{"LodDistance": 10.0}`). The converter writes the same property on the versions it
makes; `lod-props` reads them back to print "FROM 15 M" under each version:

From `examples/lod-props/src/lib.rs`, lines 207-207:

```rust
            from: properties.number("LodDistance").unwrap_or(0.0),
```

#### The same from code

The second argument of `.then`. This is the line of the engine that turns the property
into it:

From `crates/bevy_ps2/src/scene.rs`, lines 1835-1835:

```rust
                lod = lod.then(part.mesh, distance);
```

#### What the converter and the loader do

- **Build:** `properties_of` in `tools/gltf2scene.py` writes it into the scene file as
  a number, like every custom property it does not know. For an automatic version,
  `automatic_lods` puts it on the new object first.
- **Load:** `parse` in `crates/bevy_ps2/src/scene.rs` keeps it among the object's
  properties.
- **Spawn:** the `_LOD` entity gets it in its `Properties` component.
- **The frame after:** `Scenes::apply_lods` reads it (the code quoted under
  [The smallest use](#the-smallest-use-one-line)) and passes it to `Lod::then`.

#### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `auto-lod`, `Column_LOD1`: 10.0 → 5.0 | The column is coarse from the first frame and stays so: it is about 5.5 m from the camera at its nearest, the switch to coarser needs 5.5 m and the switch back 4.5 m. Its 3,840 triangles are never drawn | "the column keeps its versions made by hand and gets one automatic version" and "the column's version follows its distance, each way once" fail |
| The property taken off `Column_LOD1` | `Column_LOD1` gets the default 20 m, the same distance as `Column_LOD2`. The version made by hand is never shown: the column jumps from 3,840 triangles straight to 38 at 22 m, and straight back | "the column keeps its versions made by hand and gets one automatic version" and "the column's version follows its distance, each way once" fail |
| Text instead of a number (`"far"`) | The same as leaving it out: `apply_lods` takes only a number, else 20 m times the level | The same two fail; 7 pass |
| 0 | The coarser version from the first frame on, at any distance: the top version is never drawn | run in `lod-props` as `LodDistances` 0.0 on `UrnPlain`: "UrnPlain changes to its one coarser version and back ..." fails |
| `LodDistance` on the fine object (`Column`) as well, 5.0 | Nothing: only the `_LOD` objects' property is read. It stays in the fine object's `Properties` | All 9 pass |

#### Common mistakes

- **Put on the fine object:** it belongs on each coarser version.
- **Mixed up with `LodDistances`** (with an s): that one is a list on the *fine* object,
  for the converter, and it only applies to versions the converter makes. A version
  made by hand keeps its own `LodDistance`.

#### Used in

Every example in which `"LodDistance"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `"LodDistance"` at `examples/auto-lod/make-assets.py` line 165 | 10.0 on `Column_LOD1`, made by hand; the converter writes it on `Column_LOD2` (20) and the statue's versions (8, 16, 30) |
| [`city`](city.md#the-city-example) | `"LodDistance"` in `examples/city/assets/props/PROP_Block.glb` | On the coarser versions of the block |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `"LodDistance"` in `examples/extras/assets/props/PROP_Rock.glb` | 12.0 on `Rock_LOD1` and 24.0 on `Rock_LOD2`, set by hand in Blender |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `"LodDistance"` at `examples/lod-props/src/lib.rs` line 207 | Read from the loaded scene, without spawning, to show and check each version's distance |

#### Limits and messages

- Console status: **passed on a console**, in `auto-lod` (27 December 2026).
- Nothing happens without `lods_from_names`.
- The converter prints each automatic version's distance at the end of its line:
  `_LOD1      500 triangles (target 500)  texture 128x128       13,892 bytes  from 15 m`

### The `LodHide` property

#### What it does

The distance beyond which an object is not drawn at all: the step after its coarsest
version.

#### Where to put it in Blender

On the finest object, the one without `_LOD` in its name, or on the marker of a streamed
prop (the empty with `PropSpawn`): Object Properties → Custom Properties → New, type
Float.

#### Value and default

| | |
|---|---|
| Value | A number: metres from the camera (for a streamed prop: from the point the tiles are centred on) |
| Default | Not there: drawn at any distance, or as far as `.lod_hide(m)` on the tiles says |

#### What it becomes in the game

`Lod::hide_beyond(m)` on the object's [`Lod`](reference.md#lod). For a streamed prop,
beyond it no version of the prop is even in memory.

#### Example

The tower of the `lod` example:

From `examples/lod/make-assets.py`:

```python
glb.node("Tower", None, (0.0, 0.0, 8.0), {"PropSpawn": "Tower", "LodHide": 150.0})
```

#### The same from code

From `examples/lod/src/lib.rs`:

```rust
        lod.hide_beyond(PILLAR_HIDE),
```

#### What the converter and the loader do

The converter writes it into the scene file as a number, like every property it does not
know. For an object, `Scenes::apply_lods` in `crates/bevy_ps2/src/scene.rs` reads it when
the object's `Lod` is made:

From `crates/bevy_ps2/src/scene.rs`:

```rust
            if let Some(hide) = hide {
                lod = lod.hide_beyond(hide);
            }
```

For a prop placed in a tile, `crates/bevy_ps2/src/tiles.rs` reads it from the marker when
the tile is loaded.

#### Try changing

Edits of `examples/lod/make-assets.py`; run it again, then
`./x pc lod --release --test` (8 checks).

| Change | What you see | What the checks report |
|---|---|---|
| The tower: `"LodHide": 150.0` → `80.0` | It is gone beyond 80 m: its coarsest version, meant for 90 m and more, is never seen | 6 passed, 2 failed: "the tower went through its versions in and out again: none, 3, ...", "at 120 m only the coarsest version was in memory, never the finest" |
| `"LodHide"` taken out | Nothing to see from the checks: the tiles of this example take the tower away at 170 m (`.spawn_radius(170.0)`) in any case | All 8 pass |
| `"LodHide": "150"`, a text | As if it were not there: only a number is read | All 8 pass |

#### Common mistakes

- **On a `_LOD1` object**: only the finest object's is read.
- **Mixed up with `DrawDistance`**: that is a [draw distance](draw-distance.md), for any
  object, and marks it `OutOfDrawRange`. `LodHide` belongs to the versions, and for a
  streamed prop it also frees the memory.

#### Used in

Every example in which `"LodHide"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`lod`](lod/examples.md#the-lod-example) | `"LodHide"` at `examples/lod/make-assets.py` line 34 | 150 on the tower's place: farther away no version is drawn, and none is in memory |

#### Limits and messages

- Text instead of a number is ignored, without a message.
- For an object of a scene it works only where `lods_from_names` runs.
- The exporter must have **Include → Custom Properties** on, or it does not arrive.

## Related chapters

- [Distances: load, spawn, draw](distances.md): how levels of detail sit inside the
  three distances of a large world.
- [3D models](models.md): billboards, many copies of one mesh, and the `extras`
  example.
- [From Blender to the PS2](BLENDER.md): collections, the exporter, custom properties,
  [budgets](BLENDER.md#budgets-what-a-ps2-can-take).
- [Assets and file names](assets.md): what the build does with `assets/`.
- [Performance](performance.md): what a triangle costs.
- [Effects: fog by distance](effects/fog.md#fog-by-distance): to hide the last switch.
- Reference: [`Lod`](reference.md#lod),
  [`lods_from_names`](reference.md#lods_from_names), [`Scenes`](reference.md#scenes).
- [Glossary](glossary.md).
