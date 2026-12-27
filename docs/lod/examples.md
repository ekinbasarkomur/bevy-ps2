# Levels of detail: the three examples

Three programs to run and change: `auto-lod`, where the converter cuts a statue of 20,160
triangles to the console's budget; `lod-props`, where four identical urns become
four different things by the custom properties on them; and `lod`, where a tower comes in
four files of which only the near ones are in memory.

## The `auto-lod` example

### What it shows

Automatic levels of detail for a whole game: a statue of 20,160 triangles, cut by the
converter to 2,000 triangles and three coarser versions with smaller textures, and a
column whose version made by hand is kept. Both slide away from the camera to 45 m and
back, switching at their distances. The line at the top says which version of the
statue is drawn, its triangles and its distance.

![The example auto-lod on screen](../images/examples/auto-lod.png)
*`auto-lod` as it is: the statue and, to its right, the column.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc auto-lod --run` |
| In a browser | `./x web auto-lod --run` |
| On a console | `./x ps2 auto-lod --release --run` |
| Its checks | `./x pc auto-lod --test`, `./x web auto-lod --test`, `./x ps2 auto-lod --release --test` |

### Controls

None. Nothing here reads the controller (nor the keyboard and mouse that stand in for
it on a PC and on the web, see [Keyboard and mouse](../input.md#keyboard-and-mouse)): the
models slide by themselves, by the frame number. In the tests the checks come once
they are back; in the PC's window and on the web page they go on sliding.

### Its assets

| File | What it is | How it was made |
|---|---|---|
| `assets/lod.toml` | The game's settings for the converter, quoted whole under [A real settings file](automatic.md#a-real-settings-file). The converter reads it; it is not copied into the game | written by hand |
| `assets/props/PROP_Statue.glb` | Three objects: `Statue` (20,160 triangles, a 512x512 texture of thousands of colours, no properties), `Column` (3,840 triangles, one colour, with `LodLevels`, `LodTriangles` and `LodDistances`), and `Column_LOD1` (128 triangles, `LodDistance` = 10) | `python3 examples/auto-lod/make-assets.py`: shapes turned about an upright axis, written as a glTF file as Blender would export it, so that the repository needs no modelling program |

To change a model, edit the script and run it again; to change a setting of the whole
game, edit `lod.toml`. Either way the next build converts again and prints what it
made.

### A tour of the source

One file, `examples/auto-lod/src/lib.rs`, in reading order.

**The `App`** is quoted under [The smallest use](../lod.md#the-smallest-use-one-line). It sets
the frame clock (so the slide is the same frame by frame on every machine), runs
`setup` once in `Startup`, runs `slide`, `lods_from_names` and `hud` in `Update`, and
`note` then `checks` in `First` (the start of the next frame, when the frame before is
finished and can be looked at).

**`setup`** spawns the camera, a flat green ground made in code, the model
(`spawn_prop("Statue", ...)`, also quoted above; the root entity gets the marker
`Slider`) and the text at the top.

**`slide`** moves the root, and with it both models, by the frame number alone:

From `examples/auto-lod/src/lib.rs`, lines 141-152:

```rust
/// How far out the model is at a frame: out to `REACH` and back, at an even pace, and
/// again (the tests stop after the first time).
fn out_at(frame: u32) -> f32 {
    let part = (frame % (2 * SLIDE_FRAMES)) as f32 / SLIDE_FRAMES as f32;
    REACH * (1.0 - (part - 1.0).abs())
}

fn slide(stats: Res<FrameStats>, mut sliders: Query<&mut Transform, With<Slider>>) {
    if let Ok(mut place) = sliders.single_mut() {
        place.translation = Vec3::new(0.0, 0.0, -out_at(stats.frame));
    }
}
```

`REACH` is 40 m and the camera stands 5 m in front of the start, so the statue is
between 5 and 45 m away. This is the part that plays by itself; there is nothing to
take over.

**`lods_from_names`** is the engine's system: the feature of this chapter. The example
never builds a `Lod` itself.

**`versions`** finds an object's `Lod` by the object's name, with its distance from
the camera. Every entity of a spawned scene has a `Name`, the object's name in Blender:

From `examples/auto-lod/src/lib.rs`, lines 155-163:

```rust
fn versions<'a>(
    lods: &'a Query<(&Name, &Lod, &Mesh3d, &GlobalTransform)>,
    name: &'a str,
) -> Option<(&'a Lod, f32)> {
    let eye = EYE;
    lods.iter()
        .find(|(n, ..)| n.as_str() == name)
        .map(|(_, lod, _, at)| (lod, (at.translation() - eye).length()))
}
```

**`hud`** writes the line at the top every fifth frame, from `lod.level()` and
`lod.levels()` (quoted under [A `Lod` in your own code](../lod.md#a-lod-in-your-own-code)).

**`note`** runs first in every frame of a test run and writes down what the frame
before showed: for the statue and the column, the distance and the version, and the
triangles drawn the first time each version of the statue is seen
(`FrameStats::triangles`).

**`checks`** runs once, at frame 620, when the models are back. It reads the `Lod`s
into "ladders" of (triangles, distance) and compares them with what `lod.toml` and the
column's properties ask for:

From `examples/auto-lod/src/lib.rs`, lines 271-278:

```rust
    // Within a tenth of each target, as the converter promises (it warns past that).
    let within = |got: &[(u32, f32)], wanted: &[(u32, f32)]| {
        got.len() == wanted.len()
            && got.iter().zip(wanted).all(|(&(count, from), &(goal, at))| {
                count > 0 && count as f32 <= goal as f32 * 1.1 + 2.0 && from == at
            })
            && got.windows(2).all(|pair| pair[1].0 < pair[0].0)
    };
```

So a change to a number in `lod.toml` makes a check fail until the constants `STATUE`
and `COLUMN` at the top of the file say the same.

### What it checks

9 checks (`./x pc auto-lod --test`); the program prints each with `ok` or `FAIL`:

- the statue has a top version and three automatic ones, at their targets and distances
- the column keeps its versions made by hand and gets one automatic version
- no _LOD object is drawn by itself
- the statue's version follows its distance
- the statue went through every version, each way once
- the column's version follows its distance, each way once
- each version is drawn with its own texture
- fewer triangles are drawn the farther it is
- it is back up close at the end

What they prove:

- The first two: the **converter** did what the settings say. Four meshes for the
  statue, each within a tenth of its target and each smaller than the one before, with
  the distances 8, 16 and 30; the column's top and `_LOD1` untouched (exactly 3,840 and
  128 triangles: made by hand wins) and one automatic `_LOD2`.
- "no _LOD object is drawn by itself": **`lods_from_names`** ran, and took the `Mesh3d`
  off every `_LOD` entity.
- The three about following and switching: the **engine's `Lod`** shows each version
  only inside its band (10% past a distance going away, 10% inside it coming back) and
  switches exactly once at each distance each way: no flicker.
- "each version is drawn with its own texture": the texture is swapped with the mesh, and
  the coarser ones are the smaller ones.
- "fewer triangles are drawn": the swap really reaches the drawing; the frame's
  triangle count falls at each switch.
- "back up close": the finest version returns.

### Ideas to change

| Change | What happens |
|---|---|
| `assets/lod.toml`: `LodLevels = 3` → `5` | The build makes `Statue_LOD4` (10 triangles, 16x16, from 60 m) and `Statue_LOD5` (4 triangles, 8x8, from 120 m) as well: two more steps of the same `Lod`. The check that counts the versions of the statue fails; 8 pass |
| `assets/lod.toml`: `LodTextures = [128, 64, 32]` → `[0]` | Every version of the statue keeps the 256x256 texture: the file has 1 texture instead of 4, and 65 KB of video memory instead of 89 KB. Close up nothing changes; far away the statue keeps the sharp picture. The check "each version is drawn with its own texture" fails; 8 pass |
| `assets/lod.toml`: add `[props]` and under it `LodTopTriangles = 500` | The statue's top version is 500 triangles and its versions 125, 40 and 10 (shares of the top one). The column's warning now names a budget of 500; all 9 checks still pass: they accept a version under its target |
| `make-assets.py`: `Column_LOD1`'s `"LodDistance": 10.0` → `5.0`, run the script | The column is coarse from the first frame and stays so: it is about 5.5 m from the camera at its nearest, the switch to coarser needs 5.5 m and the switch back 4.5 m. Its 3,840 triangles are never drawn. The checks "the column keeps its versions made by hand and gets one automatic version" and "the column's version follows its distance, each way once" fail |
| `make-assets.py`: name the object `Column_lod1`, run the script | `Column_lod1` is no longer a version of `Column` but an object of its own, drawn on top of it all the time. The converter now treats `Column` as any other model: it cuts it to 2,000 triangles and makes `Column_LOD1` (500) and `Column_LOD2` (20) itself. It also makes three versions of `Column_lod1`: 11 objects in the file instead of 7. The check "the column keeps its versions made by hand and gets one automatic version" fails; 7 pass |
| `src/lib.rs`: take `lods_from_names` out of the `Update` systems and the `use` line | The same: the models look right, every version is drawn, and the line at the top stays empty, because no entity has a `Lod` to read; all 8 fail: every one of them reads the `Lod`s or what `note` wrote down from them |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `TextureId` at `src/lib.rs` line 81 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 136 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/lod.toml` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 92 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 104 |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Statue.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 148 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 88 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 89 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 191 |
| [Markers and templates](../levels/placing.md#markers-and-templates) | `.spawn_prop` at `src/lib.rs` line 125 |
| [Level of detail by distance](../lod.md#level-of-detail-by-distance) | `Lod` at `src/lib.rs` line 156; `lods_from_names` at line 97 |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../lod.md#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `src/lib.rs` line 291; `lods_from_names` at line 97 |
| [The `LodDistance` property](../lod.md#the-loddistance-property) | `"LodDistance"` at `make-assets.py` line 165 |
| [Automatic levels of detail](automatic.md) | `"LodLevels"` at `make-assets.py` line 163; the file `assets/lod.toml` |
| [The `LodLevels` property](automatic.md#the-lodlevels-property) | `"LodLevels"` at `make-assets.py` line 163 |
| [The `LodTopTriangles` property](automatic.md#the-lodtoptriangles-property) | `"LodTopTriangles"` at `assets/lod.toml` line 7 |
| [The `LodTopTexture` property](automatic.md#the-lodtoptexture-property) | `"LodTopTexture"` at `assets/lod.toml` line 8 |
| [The `LodTriangles` property](automatic.md#the-lodtriangles-property) | `"LodTriangles"` at `make-assets.py` line 163 |
| [The `LodTextures` property](automatic.md#the-lodtextures-property) | `"LodTextures"` at `assets/lod.toml` line 14 |
| [The `LodColours` property](automatic.md#the-lodcolours-property) | `"LodColours"` at `assets/lod.toml` line 15 |
| [The `LodDistances` property](automatic.md#the-loddistances-property) | `"LodDistances"` at `make-assets.py` line 163 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 118; `Camera3d` at line 109 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 250 |

- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Lod`](../reference.md#lod),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 2 files in `examples/auto-lod/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](../assets.md)).

### Console status

Passed on a console on 27 December 2026: 9 of 9 checks.

### Files

`examples/auto-lod/src/lib.rs`; `assets/` holds `lod.toml` (the converter's settings) and
the statue and column, made by `make-assets.py`.

### See also

- [`lod-props`](#the-lod-props-example): the same settings on single objects.
- [`extras`](../models/billboards-and-copies.md#the-extras-example): versions made by hand in Blender.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## The `lod-props` example

### What it shows

Level-of-detail settings as custom properties of an object: four identical urns of 4,032
triangles, each made into something else by `LodTopTriangles`, `LodTopTexture`,
`LodLevels` with `LodTextures` and `LodColours`, or `NoAutoLod`.

On screen: the four urns in a row, `UrnTop` on the left, then `UrnLevels`, `UrnPlain`
and `UrnKept`. Under them, one column for every version the converter made (TOP,
LEVELS, LEVELS 1 for `UrnLevels_LOD1`, ...): its triangles, its texture's size, from
how far it is shown, and the texture itself as a square. The urns slide away to 44 m
and back; the line at the top says how far they are and which version of `UrnLevels`
and `UrnPlain` is drawn (0 is the top version).

![Four urns in a row up close, with seven columns of numbers and seven texture squares under them](../images/lod/urns-near.png)
*`lod-props` up close: every urn is drawn with its top version.*

![The urns at 23 metres; the line at the top says LEVELS 1, PLAIN 1](../images/lod/urns-middle.png)
*At 23 metres, past the first distance (15 m): `UrnLevels` and `UrnPlain` are drawn
with their 149-triangle versions. The numbers at the bottom do not change: they are
what the converter made, not what is drawn.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc lod-props --run` |
| In a browser | `./x web lod-props --run` |
| On a console | `./x ps2 lod-props --release --run` |
| Its checks | `./x pc lod-props --test`, `./x web lod-props --test`, `./x ps2 lod-props --release --test` |

### Controls

Nothing to steer: the example reads neither the controller nor the keyboard and mouse
that stand in for it ([Keyboard and mouse](../input.md#keyboard-and-mouse)). Everything
plays by itself; in the tests the checks come once the urns are back; in the PC's
window and on the web page they go on sliding.

### Its assets

| File | What it is | How it was made |
|---|---|---|
| `assets/lod.toml` | The game's settings: `[default]` with `LodTopTriangles = 600` and `LodLevels = 1`. Every model is cut to 600 triangles and gets one coarser version, unless its own properties say otherwise | written by hand |
| `assets/props/PROP_Urns.glb` | Four objects, each with a mesh of its own of the same shape (4,032 triangles), one shared 512x512 texture of thousands of colours, and the custom properties of the `URNS` table | `python3 examples/lod-props/make-assets.py` |

The properties are in the table at the top of the script, quoted under
[Where settings go](automatic.md#where-settings-go). The script writes them as the "extras" of each
object, which is what Blender's exporter does with custom properties: a whole number is
an Int, a list a Float Array, `True` a Boolean. To try a setting, change a value in
`URNS`, run the script, and build: the build prints what the converter made, and the
numbers on screen change with it.

```text
gltf2scene:   level of detail 'UrnTop': source 4,032 triangles, 512x512
gltf2scene:     top      1,500 triangles (target 1,500)  texture 64x64         34,804 bytes  up close
gltf2scene:   level of detail 'UrnLevels': source 4,032 triangles, 512x512
gltf2scene:     top        599 triangles (target 600)  texture 256x256       14,518 bytes  up close
gltf2scene:     _LOD1      149 triangles (target 150)  texture 64x64          4,586 bytes  from 15 m
gltf2scene:     _LOD2       37 triangles (target 38)  texture 16x16          1,482 bytes  from 30 m
gltf2scene:   level of detail 'UrnPlain': source 4,032 triangles, 512x512
gltf2scene:     top        599 triangles (target 600)  texture 256x256       14,518 bytes  up close
gltf2scene:     _LOD1      149 triangles (target 150)  texture 128x128        4,586 bytes  from 15 m
```

There is no line for `UrnKept`: `NoAutoLod` keeps the converter away from it. The whole
prop is 7 meshes of 7,065 triangles and 5 textures (94 KB of video memory).

The four urns must be four meshes, not one mesh used four times: objects that share a
mesh share what the converter makes of it ([The settings](automatic.md#the-settings)).

### A tour of the source

One file, `examples/lod-props/src/lib.rs`. Its question is: the settings never reach
the game, so how can a game show what they did? By reading what was *made*.

**The `App`** (in `main`) is `auto-lod`'s, quoted under
[The smallest use](../lod.md#the-smallest-use-one-line), with one more resource, `Made`.
`setup` runs once; `slide`, the engine's `lods_from_names` and `hud` run every frame;
`note` and `checks` run at the start of the next frame and look at the one before.
`Made` holds what the converter made, `Seen` what each frame showed.

**`read`** is the heart of the example. It walks the objects of the loaded scene
*without spawning anything* and writes down, for each version of each urn, three
things a game can ask the engine: the triangles of its mesh, the size of its texture,
and its `LodDistance`.

From `examples/lod-props/src/lib.rs`, lines 189-210:

```rust
    for (name, _, properties) in scenes.objects(scene) {
        made.settings_in_game |= SETTINGS.iter().any(|setting| properties.has(setting));
        // `UrnLevels_LOD2` is version 2 of `UrnLevels`.
        let (base, level) = match name.rsplit_once("_LOD") {
            Some((base, level)) => (base, level.parse().unwrap_or(0)),
            None => (name, 0),
        };
        let (Some(urn), Some(part)) = (
            URNS.iter().position(|&urn| urn == base),
            scenes.mesh_named(scene, name),
        ) else {
            continue;
        };
        made.versions.push(Version {
            urn,
            level,
            triangles: meshes.get(part.mesh).map_or(0, Mesh::triangle_count) as u32,
            texture: part.texture.map_or((0, 0), |t| display.texture_size(t)),
            from: properties.number("LodDistance").unwrap_or(0.0),
            square: (0, 0, 0),
        });
    }
```

- `scenes.objects(scene)` gives every object's name, place and custom properties.
- The first line inside the loop notes whether any of the eight settings is among
  them. None is: the converter dropped them.
- The name is split at `_LOD`, exactly as the engine does, to know which urn and which
  version this object is.
- `scenes.mesh_named(scene, name)` is the `Mesh3d` the object would be spawned with:
  its mesh and its texture.

**`setup`** spawns the camera and the ground, then loads the prop, reads it, and only
then spawns it, under a root of its own that will slide:

From `examples/lod-props/src/lib.rs`, lines 238-241:

```rust
    let scene = scenes.load_prop("Urns", &mut display, &mut meshes).unwrap();
    *made = read(&scenes, scene, &display, &meshes);
    let root = commands.spawn((Slider, Transform::IDENTITY)).id();
    scenes.spawn_under(scene, root, &mut commands);
```

The rest of `setup` lays out one column per version: four lines of small text, and the
version's texture as a `Sprite` square, so that the smaller and flatter textures can be
seen though the engine's `Lod` keeps the top texture on the model:

From `examples/lod-props/src/lib.rs`, lines 285-290:

```rust
        if let Some(texture) = textures[i] {
            commands.spawn((
                Sprite::new(texture, Vec2::splat(side as f32)),
                Transform::from_xyz(x as f32, y as f32, 1.0),
            ));
        }
```

**`slide`** is `auto-lod`'s: the root goes out 40 m and back in 600 frames, by the
frame number. The camera stands 3.6 m in front, hence "44 M" at the far end. This is
the part that plays by itself.

**`hud`** writes the top line every fifth frame; a version is `Lod::level()` of the
urn's entity, found by its `Name`, or 0 for an urn that has no `Lod`:

From `examples/lod-props/src/lib.rs`, lines 336-342:

```rust
    let show = |name: &str| version_of(&lods, name).map_or(0, |(level, _)| level);
    text.text = format!(
        "{:.0} M   LEVELS {}   PLAIN {}",
        out_at(stats.frame) + EYE.z,
        show("UrnLevels"),
        show("UrnPlain")
    );
```

**`note`** writes down, each frame of a test run, the distance and version of
`UrnLevels` and `UrnPlain`, and the triangles drawn up close and at the far end.

**`checks`** runs once at frame 620. It takes a picture of the screen
(`Snapshot::take`) and counts the colours inside the three squares of `UrnLevels`
(`colours_in`), then compares everything with the constants at the top of the file.
Triangle counts may be a tenth off their target; distances and texture sides must be
exact:

From `examples/lod-props/src/lib.rs`, lines 433-440:

```rust
    // Triangles: at the target or up to a tenth off it (the simplifier stops where one
    // more step would tear a seam; the build warns past a tenth). Distance: exactly.
    let triangles = |got: &[(u32, u32, f32)], wanted: &[(u32, u32, f32)]| {
        got.len() == wanted.len()
            && got.iter().zip(wanted).all(|(got, wanted)| {
                (got.0 as f32 - wanted.0 as f32).abs() <= wanted.0 as f32 * 0.1 && got.2 == wanted.2
            })
    };
```

The engine cannot be asked how many colours a texture has, so the example draws each
texture as a square, reads the picture back and counts:

From `examples/lod-props/src/lib.rs`, lines 390-401:

```rust
fn colours_in(snap: &Snapshot, half_height: i32, (x, y, half): (i32, i32, i32)) -> usize {
    let mut found: Vec<u32> = Vec::new();
    for row in (half_height - y - half + 3)..(half_height - y + half - 3) {
        for column in (320 + x - half + 3)..(320 + x + half - 3) {
            let colour = snap.pixel(column as u32, row as u32) & 0x00FF_FFFF;
            if let Err(place) = found.binary_search(&colour) {
                found.insert(place, colour);
            }
        }
    }
    found.len()
}
```

It also prints two lines with everything it measured, which is the quickest way to see
what a change did:

```text
UrnTop [(1500, 64, 0.0)]; UrnLevels [(599, 256, 0.0), (149, 64, 15.0), (37, 16, 30.0)]; UrnPlain [(599, 256, 0.0), (149, 128, 15.0)]; UrnKept [(4032, 256, 0.0)]
colours on screen of UrnLevels' textures [73, 32, 4]; switches: UrnLevels [(0, 1), (1, 2), (2, 1), (1, 0)], UrnPlain [(0, 1), (1, 0)]; triangles drawn near 6747 far 5735
```

### What it checks

12 checks in its source (`./x pc lod-props --test` runs them and prints each with `ok` or
`FAIL`):

- the prop has seven objects: four urns and the three versions the converter added
- LodTopTriangles: UrnTop has 1,500 triangles, not the 600 of lod.toml, and no coarser
  version
- LodTopTexture: UrnTop's texture is 64x64, the others' top versions' 256x256
- LodLevels: UrnLevels has two coarser versions, a quarter and a sixteenth of its 600
  triangles, from 15 and 30 m
- LodTextures: the textures of UrnLevels' versions are 256, 64 and 16 a side
- LodColours: on screen UrnLevels' textures show over 32 colours, then at most 32, then at
  most 4
- with no properties, UrnPlain is what lod.toml says: 600 triangles and one version of 150
  with a 128x128 texture
- NoAutoLod: UrnKept keeps all 4,032 triangles and gets no coarser version, though
  lod.toml cut its twin
- none of the settings is among an object's properties in the game
- UrnLevels goes through its three versions by distance, each way once
- UrnPlain changes to its one coarser version and back; UrnTop and UrnKept have no Lod
- no _LOD object is drawn by itself, and fewer triangles are drawn far away

What they prove:

- **Seven objects:** the converter added exactly three `_LOD` objects, and none for
  `UrnTop` and `UrnKept`. Any setting that adds or removes a version fails this first.
- **The six named after a setting** each prove that one property of one object did its
  work *and won over* `lod.toml`: 1,500 against the file's 600; a 64x64 texture against
  256; two versions against one; the textures' sides; the colours as counted on the
  screen itself, since the engine cannot be asked.
- **`UrnPlain`:** an object without properties is exactly what the file and the
  defaults say. It is the control: the others are compared with it.
- **`NoAutoLod`:** the kept urn has every triangle of its source, while its twin was
  cut to less than a quarter.
- **None of the settings in the game:** the settings are the converter's; a game
  cannot ask an object for its `LodTopTriangles`.
- **The last three** are the engine's part, as in `auto-lod`: versions follow the
  distance with no flicker; an object with no coarser version gets no `Lod`; no `_LOD`
  object is drawn on its own; fewer triangles are drawn far away (5,735 against 6,747).

### Ideas to change

Change a value in `URNS` in `make-assets.py`, run `python3
examples/lod-props/make-assets.py`, then `./x pc lod-props --run`. A check fails until
the constants at the top of `src/lib.rs` say the same; that is what they are for.

| Change | What happens |
|---|---|
| `UrnKept`: `"NoAutoLod": True` → `False` | It becomes 599 triangles with a `UrnKept_LOD1` (149 triangles, 128x128, from 15 m); an eighth column appears; triangles drawn up close fall from 6,747 to 3,314. Three checks fail (seven objects, NoAutoLod, "UrnTop and UrnKept have no Lod") |
| `UrnLevels`: `"LodColours": [32.0, 4.0]` → `[32.0, 16.0]` | The fourth square gets more shades: colours on screen 73, 32, 16. Only the LodColours check fails |
| `UrnTop`: `"LodTopTriangles": 1500` → `0.5`, `"LodTopTexture": 64` → `32` | 2,016 triangles (a share: half) and a 32x32 texture. The LodTopTriangles and LodTopTexture checks fail |
| `UrnLevels`: `"LodLevels": 2` → `3` | `UrnLevels_LOD3` appears: 9 triangles, 8x8, from 60 m; an eighth column. Four checks fail (seven objects, LodLevels, LodTextures, LodColours) |
| `UrnLevels`: `"LodTextures": [64.0, 16.0]` → `[0]` | Both coarser versions keep the top 256x256 texture and its 73 colours: three squares alike. The LodTextures and LodColours checks fail |
| `assets/lod.toml`: `LodTopTriangles = 600` → `60` (no script to run) | `UrnLevels` and `UrnPlain` come out at 60 triangles (their coarser versions at 15 and 4): up close they are broken, angular shapes beside two round urns. `UrnTop` (its own 1,500) and `UrnKept` (`NoAutoLod`) do not change. The checks "LodLevels: UrnLevels has two coarser versions ..." and "with no properties, UrnPlain is what lod.toml says ..." fail |
| `src/lib.rs`: `const REACH: f32 = 40.0;` → `20.0` | The urns turn back at 24 m. `UrnLevels` reaches its first coarser version and never its second, which needs 33 m (30 m and a tenth): the top line never says `LEVELS 2`; only "UrnLevels goes through its three versions by distance, each way once" fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 287; `TextureId` at line 250 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 294 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/lod.toml` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 171 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 184; `SceneId` at line 184 |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Urns.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 312 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 167 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 168 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 351 |
| [Level of detail by distance](../lod.md#level-of-detail-by-distance) | `Lod` at `src/lib.rs` line 319; `lods_from_names` at line 177 |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../lod.md#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `src/lib.rs` line 192; `lods_from_names` at line 177 |
| [The `LodDistance` property](../lod.md#the-loddistance-property) | `"LodDistance"` at `src/lib.rs` line 207 |
| [Automatic levels of detail](automatic.md) | `"LodLevels"` at `make-assets.py` line 33; the file `assets/lod.toml` |
| [The `LodLevels` property](automatic.md#the-lodlevels-property) | `"LodLevels"` at `make-assets.py` line 33 |
| [The `LodTopTriangles` property](automatic.md#the-lodtoptriangles-property) | `"LodTopTriangles"` at `make-assets.py` line 33 |
| [The `LodTopTexture` property](automatic.md#the-lodtoptexture-property) | `"LodTopTexture"` at `make-assets.py` line 33 |
| [The `LodTriangles` property](automatic.md#the-lodtriangles-property) | `"LodTriangles"` at `src/lib.rs` line 103 |
| [The `LodTextures` property](automatic.md#the-lodtextures-property) | `"LodTextures"` at `make-assets.py` line 34 |
| [The `LodColours` property](automatic.md#the-lodcolours-property) | `"LodColours"` at `make-assets.py` line 34 |
| [The `LodDistances` property](automatic.md#the-loddistances-property) | `"LodDistances"` at `src/lib.rs` line 106 |
| [The `NoAutoLod` property](automatic.md#the-noautolod-property) | `"NoAutoLod"` at `make-assets.py` line 36 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 232; `Camera3d` at line 223 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 414 |

- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Lod`](../reference.md#lod),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text),
  [`TextureId`](../reference.md#textureid). Crates: `ps2-rt`, `ps2-gs`, `bevy_ps2`.

### Console status

Built for the console (the program uses 2,037 KiB of the 4,096 KiB a program may), not
run on one yet.

### Files

- `examples/lod-props/src/lib.rs`: the program
- `examples/lod-props/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/lod-props/assets/`: what the game reads by name; `lod.toml`; `props/`:
  `PROP_Urns.glb`

### See also

- [`auto-lod`](#the-auto-lod-example): the same settings for a whole game, in
  `lod.toml`, and a version made by hand.
- [`extras`](../models/billboards-and-copies.md#the-extras-example): versions made by hand in Blender.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.

## The `lod` example

### What it shows

A runner goes 200 m to a tower and back. The tower is four files, from a round top of
24 by 16 squares to a plain box; the one drawn is chosen by its distance, only the
versions near that distance are in memory, and beyond 150 m there is no tower at all.
Beside it stands a pillar with six meshes made in code, switched by a
[`Lod`](../reference.md#lod).

![The start: the tower is 200 m away and not drawn, as the words say; the runner stands on the grass](../images/examples/lod.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc lod --run` |
| In a browser | `./x web lod --run` |
| On a console | `./x ps2 lod --release --run` |
| Its checks | `./x pc lod --test`, `./x web lod --test`, `./x ps2 lod --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Run |

On a console and in the tests a script runs for the first 1,900 frames.

### Its assets

One level, its collision, and the tower as four props: `PROP_Tower`, `PROP_Tower_LOD1`,
`_LOD2` and `_LOD3`. `make-assets.py` writes them. In the level the tower is an empty:

From `examples/lod/make-assets.py`:

```python
glb.node("Tower", None, (0.0, 0.0, 8.0), {"PropSpawn": "Tower", "LodHide": 150.0})
```

[`PropSpawn`](../levels/placing.md#the-propspawn-property) says which prop,
[`LodHide`](../lod.md#the-lodhide-property) how far it is drawn. The distances of the
versions are the game's.

### A tour of the source

**The world** is one level streamed by distance. One line names the tower's distances:

From `examples/lod/src/lib.rs`:

```rust
            Tiles::level("Lookout")
                .load_radius(250.0)
                .spawn_radius(170.0)
                .hysteresis(MARGIN)
                .prop_lods("Tower", &VERSIONS)
                .prop_budget(3, 4, 96),
```

`VERSIONS` is 20, 45 and 90 m; `prop_budget(3, ..)` allows three prop files in memory at
once, so the tower's four never fit together ([versions by distance](../tiles/radii.md#versions-by-distance)).

**`setup`** makes the pillar. A `Lod` takes as many meshes as you give it:

From `examples/lod/src/lib.rs`:

```rust
    let mut lod = Lod::new(finest);
    for (n, distance) in PILLAR_STEPS.iter().enumerate() {
        let mesh = meshes.add(Mesh::cuboid(Vec3::new(1.0, 5.0 - n as f32 * 0.5, 1.0)));
        lod = lod.then(mesh, *distance);
    }
```

**`run`** moves the runner by the script or the stick, tells the tiles where the middle of
the world is, and walks on the collision of whatever is loaded:

From `examples/lod/src/lib.rs`:

```rust
    tiles.center_on(feet);
    if !tiles.is_loaded(LEVEL) {
        return;
    }
```

**`watch`** writes down which version of the tower shows
(`tiles.prop_shown(LEVEL, object)`), which are in memory (`tiles.prop_loaded("Tower", v)`)
and which mesh the pillar has (`lod.level()`).

### What it checks

8 checks in its source (`./x pc lod --test` runs them and prints each with `ok` or `FAIL`):

- the runner went to the tower and back
- the tower went through its versions in and out again: none, 3, 2, 1, 0, 1, 2, 3, none
- standing at 45 m and swaying 3 m, the version did not flicker
- far away (200 m, beyond its 150 m) no version was in memory
- at 120 m only the coarsest version was in memory, never the finest
- never more than three versions in memory, in their budgets
- the pillar's Lod went through all six meshes and was hidden far away
- something was drawn

The first two are the whole journey. The third is why there is a margin: the runner sways
3 m to and fro exactly where the version changes. The next three are about memory: nothing
of the tower far away, only the box at 120 m, never more than three files. The seventh is
the pillar's.

### Ideas to change

| Change | What happens |
|---|---|
| `.prop_lods("Tower", &VERSIONS)` taken out | The tower has one version, the finest, in memory and drawn at every distance. 2 checks fail |
| `MARGIN` 8.0 → 0.0 | Standing at 45 m and swaying, the runner sees the tower change 6 times. 2 checks fail |
| `VERSIONS` `[20, 45, 90]` → `[10, 20, 30]` | The finest version is never seen: the runner does not come within 10 m. The distances are so close together that four versions are wanted at once, and the three slots make one wait 114 times. 2 checks fail |
| `lod.hide_beyond(PILLAR_HIDE)` → `lod` | The pillar is drawn at any distance, in its last mesh. 1 check fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 141 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/collision/COL_Lookout.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 86 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 154 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Lookout.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Lookout.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Tower.glb` |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 55 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `.collision` at `src/lib.rs` line 197 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 155 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 157 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 169 |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` at `make-assets.py` line 34 |
| [Level of detail by distance](../lod.md#level-of-detail-by-distance) | `Lod` at `src/lib.rs` line 120 |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../lod.md#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `make-assets.py` line 42 |
| [The `LodHide` property](../lod.md#the-lodhide-property) | `"LodHide"` at `make-assets.py` line 34 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 114; `Camera3d` at line 132 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 269 |
| [A world in tiles](../tiles.md#a-world-in-tiles) | `Tiles` at `src/lib.rs` line 89 |
| [Memory: slots and budgets](../tiles.md#memory-slots-and-budgets) | `.prop_budget` at `src/lib.rs` line 94; `.stats` at line 268 |
| [Two radii: loaded, then spawned](../tiles/radii.md#two-radii-loaded-then-spawned) | `.spawn_radius` at `src/lib.rs` line 91; `.load_radius` at line 90 |
| [Versions by distance](../tiles/radii.md#versions-by-distance) | `.prop_lods` at `src/lib.rs` line 93; `.prop_shown` at line 225; the file `assets/props/PROP_Tower_LOD1.glb` |

- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Lod`](../reference.md#lod),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text),
  [`TileCoord`](../reference.md#tilecoord), [`Tiles`](../reference.md#tiles). Crates: `ps2-rt`,
  `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 8 of 8 checks, with the files
coming through the network. The loader has changed since, and with it 7 of 8 passed: one
check read the versions a frame too early. The check has been mended and has not run there
again.

### Files

- `examples/lod/src/lib.rs`: the program
- `examples/lod/make-assets.py`: the script that makes its assets (run it again to change
  them)
- `examples/lod/assets/`: what the game reads by name; `collision/`: `COL_Lookout.glb`;
  `levels/`: `LVL_Lookout.glb`; `props/`: `PROP_Tower.glb`, `PROP_Tower_LOD1.glb`,
  `PROP_Tower_LOD2.glb`, `PROP_Tower_LOD3.glb`

### See also

- [`auto-lod`](#the-auto-lod-example): versions the converter makes.
- [`fields`](../tiles/examples.md#the-fields-example): versions of a beacon in a world of
  tiles.
- [`city`](../city.md#the-city-example): three sorts of building, each with its versions
  made another way.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.
