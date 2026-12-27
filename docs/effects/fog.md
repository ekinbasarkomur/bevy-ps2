# Fog by distance

The further a mesh is from the camera, the more of one colour it takes, until it is that
colour and nothing else. Fog hides the far end of a level (so less has to be drawn),
gives depth to a long view, and, with the sky's horizon in the same colour, makes the
ground melt into the sky.

![Red posts in a row fade into grey mist; a thin yellow beacon on the left stays bright; a coloured pond lies in front](../images/effects/mist.png)
*The `mist` example: fog from 8 to 30 metres. Each post is 4 metres further than the
one before; the last stands beyond the fog's end. The yellow beacon carries `NoFog`.*

> **Passed on a console** on 27 December 2026 (`fog`, 11 checks; `mist`, 17). There fogged meshes
> go to the vector unit (the small processor that prepares triangles for the graphics
> chip), through two programs of their own, which give exactly what their references on a
> PC give (`vu1test`). **The picture is not exactly the PC's**, though: its checksum
> differs. The checks of colours pass within 3 steps of 255. How the graphics chip mixes the
> fog's colour in and how it steps fog across a triangle are taken from open
> documentation, not measured (see [What fog costs](#what-fog-costs)).

## Switch it on

Fog is one resource (one value for the whole game;
[Bevy in brief](../bevy-in-brief.md) explains resources and components),
[`Fog`](../reference.md#fog): a colour, the distance where it begins
and the distance where nothing else is left, in metres from the camera. `examples/mist`
names the three numbers at its top:

From `examples/mist/src/lib.rs`, lines 37-42:

```rust
/// The mist, which is also the sky's horizon: that is what makes the two join.
const MIST: Color = Color(168, 178, 190);
const OVERHEAD: Color = Color(70, 100, 150);
/// Where the mist begins and where nothing else is left, in metres from the camera.
const START: f32 = 8.0;
const END: f32 = 30.0;
```

and switches the fog on in a system, eleven frames in (it first looks at the scene
without fog, to compare):

From `examples/mist/src/lib.rs`, lines 231-234:

```rust
    let step = story.step;
    if step == FOG_ON {
        commands.insert_resource(Fog::new(MIST, START, END));
    }
```

- `Color(168, 178, 190)` is red, green and blue, each from 0 to 255: a pale blue-grey.
- `Fog::new(colour, start, end)` makes the value; `commands.insert_resource(...)` hands
  it to the game. From the next frame every mesh is fogged: lit or baked, textured or
  not, see-through or solid.
- Nearer than `start` (8 metres) nothing changes. From `end` (30 metres) on a mesh is
  the fog's colour and nothing else. In between the two are mixed, in a straight line
  over the distance.

A game that wants fog from its first frame inserts it where it builds its `App`
instead, with `.insert_resource(Fog::new(MIST, START, END))`, in the same way `mist`
inserts its `ClearColor` and `Sky` ([below](#make-the-horizon-join)).

The three numbers are all there is to set, and any values work: a thin haze over a big
world (`examples/fog` uses 45 to 95 metres with the camera seeing to 100), thick fog in
a cave (3 to 12 metres), a coloured one for a poisoned swamp. The fog is a straight line
over distance between `start` and `end`: that is the one kind the graphics chip does in
hardware, at no cost per pixel. (A curved fog, thinning out slowly, would need more work
per corner on the vector unit; it is not offered.)

## Change it, and take it out again

The resource can be replaced or removed at any time. `examples/fog` does all of it in
one small system: a wide fog, then a thick one in another colour, then none, then fog
again together with coloured lights.

From `examples/fog/src/lib.rs`, lines 49-51:

```rust
/// Two fogs: a game world's, and a thick one in another colour.
const WIDE: (Color, f32, f32) = (Color(170, 180, 190), 45.0, 95.0);
const THICK: (Color, f32, f32) = (Color(150, 110, 170), 10.0, 40.0);
```

From `examples/fog/src/lib.rs`, lines 136-155:

```rust
fn fog_of((color, start, end): (Color, f32, f32)) -> Fog {
    Fog::new(color, start, end)
}

/// Switches the fog on, changes it, takes it out, and puts it back under coloured lights.
fn script(mut commands: Commands, mut story: ResMut<Story>) {
    match story.step {
        WIDE_ON => commands.insert_resource(fog_of(WIDE)),
        // Inserting it again replaces it: a game can change its fog at any time.
        THICK_ON => commands.insert_resource(fog_of(THICK)),
        FOG_OFF => commands.remove_resource::<Fog>(),
        LIGHTS_ON => {
            commands.insert_resource(Ambient::new(Color(235, 235, 245), Color(120, 120, 110)));
            commands.insert_resource(fog_of(THICK));
        }
        _ => {}
    }
    story.shown = Some(story.step);
    story.step += 1;
}
```

`script` runs once a frame (it is registered in `Update`) and `story.step` counts the
frames. Inserting a `Fog` when there is one already replaces it;
`commands.remove_resource::<Fog>()` switches fog off, and every mesh is as it was. A
system can also change the fields of the resource it has (`fog.start`, `fog.end`,
`fog.color` are public): a `start` and `end` that close in over a few seconds make
weather.

## Make the horizon join

The [`Sky`](../reference.md#sky) is not fogged, and neither is the
[`ClearColor`](../reference.md#clearcolor) (the colour the screen is wiped to before
anything is drawn). Give the fog the colour the sky has at the horizon, and where the
level fades out the sky takes over without a seam. `mist` uses its one constant `MIST`
three times: for the clear colour, for the sky's horizon and what is below it, and for
the fog.

From `examples/mist/src/lib.rs`, lines 109-112:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(MIST))
        .insert_resource(Sky::new(OVERHEAD, MIST, MIST))
```

`Sky::new(top, horizon, below)` takes the colour overhead, at the horizon and below it
([A sky](../lighting/shadows-and-sky.md#a-sky)).

Set the camera's `far` (how far it draws) at or a little beyond the fog's `end`: what is
further away is all one colour anyway, and need not be drawn. A `far` that is *nearer*
than the fog's end cuts things off while they can still be seen
([Try changing](#try-changing) shows it).

## Leave something out

An entity with [`NoFog`](../reference.md#nofog) beside its `Mesh3d` is drawn as if there
were no fog: a beacon that must be seen from anywhere, a pickup's marker, or a sky dome
and far mountains that are meshes of their own.

From `examples/mist/src/lib.rs`, lines 163-166:

```rust
    // The beacon: baked, and the fog leaves it alone.
    let mut beacon = Mesh3d::new(post, BEACON_COLOUR);
    beacon.unlit = true;
    commands.spawn((beacon, NoFog, Transform::from_translation(BEACON)));
```

`NoFog` has no fields: being there is all it says. `beacon.unlit = true` is a separate
matter (the beacon ignores the lights and shows exactly `BEACON_COLOUR`); a lit mesh can
carry `NoFog` just as well. From Blender the same is a custom property on the object:
[the `NoFog` property](#the-nofog-property).

2D things (rectangles, sprites, text) are never fogged.

## Cut long surfaces into pieces

Fog is worked out at the corners of triangles and blended in between, the way light is.
A floor made of one triangle that runs from your feet to the far distance has "no fog"
at one corner and "all fog" at another, and a straight blend between the two is not
what the middle should look like. Give floors and long walls an edge every few metres.
`mist` builds its ground as 20 pieces of 4 metres:

From `examples/mist/src/lib.rs`, lines 132-145:

```rust
    // The ground: 20 pieces of 4 metres, from just in front of the camera to 81 metres.
    let (mut positions, mut triangles) = (Vec::new(), Vec::new());
    for row in 0..=20u16 {
        let z = -1.0 - 4.0 * row as f32;
        positions.extend([Vec3::new(-12.0, 0.0, z), Vec3::new(12.0, 0.0, z)]);
        if row > 0 {
            let at = row * 2;
            triangles.extend([[at - 2, at - 1, at], [at - 1, at + 1, at]]);
        }
    }
    let ground = meshes.add(Mesh::new(positions, triangles));
    let mut ground = Mesh3d::new(ground, GROUND_COLOUR);
    ground.unlit = true;
    commands.spawn((ground, Transform::default()));
```

Each turn of the loop adds two corners, 4 metres further along −z (the camera looks
along −z), and from the second turn on two triangles that join them to the two before.
A level cut into tiles for baked light is already fine.

What happens without the cuts: the same scene with the ground as one piece of 80 metres
(two triangles).

![The mist scene as it is: green ground that fades evenly into the mist](../images/effects/mist.png)
![The same scene with the ground as one long piece: the ground is milky from the camera's feet on, and its far corners are wrong](../images/effects/mist-long-ground.png)
*Above: the ground in 20 pieces of 4 metres. Below: one piece of 80 metres. Its near
corners say "no fog" and its far corners "all fog", and everything in between is a
blend of the two: fog right at the camera's feet, where there should be none.*

## How it works

```text
fog value
   255 |───────────╲                     the mesh's own colour
       |            ╲
       |             ╲                   a mix of the two
       |              ╲
     0 |               ╲─────────────    the fog's colour, nothing else
       +-----------+----+------------→   depth in front of the camera
                 start  end
```

- The distance is the mesh corner's **depth straight ahead of the camera**, not the
  length of the line of sight. That number is there anyway, so fog costs the vector unit
  almost nothing; the price is that turning on the spot changes the fog at the edges of
  the picture a little.
- A corner gets a fog value from 255 (nearer than `start`: no fog) to 0 (beyond `end`).
  The graphics chip steps the value across the triangle and shows, per colour channel,
  `(colour × value + fog colour × (256 − value)) / 256`, after the texture and before
  see-through mixing. A value of 255 is therefore 255 parts in 256: with fog on, the
  nearest things can be one step darker or lighter than without.
- A [`BlobShadow`](../reference.md#blobshadow) fades with distance as the ground under it
  does.
- In the engine: the first `Fog` a game inserts puts a small job on the plugin's list
  (`enlist_fog` in `crates/bevy_ps2/src/render3d.rs`). Every frame it hands the fog to
  the renderer, and `collect_effects` lists the entities with `NoFog`. A game that never
  names `Fog` has none of this code in its program.

The posts of `mist` show the line. The program prints their colours without fog and in
it; a post's own colour (lit) is red 139, green 49, blue 35, the fog's is 168, 178, 190:

| Post at | Depth of its front | Fog value | Colour on screen (red, green, blue) |
|---|---|---|---|
| 4 m | 3.8 m | 255 | 139, 49, 35 |
| 8 m | 7.8 m | 255 | 139, 49, 35 |
| 12 m | 11.8 m | 210 | 144, 72, 62 |
| 16 m | 15.8 m | 164 | 149, 95, 90 |
| 20 m | 19.8 m | 118 | 154, 118, 118 |
| 24 m | 23.8 m | 71 | 159, 142, 147 |
| 28 m | 27.8 m | 25 | 165, 165, 174 |
| 34 m | 33.8 m | 0 | 168, 178, 190 |

For the post at 12 metres: red is (139 × 210 + 168 × 46) / 256 = 144.

## Settings and defaults

There are no defaults: `Fog::new` takes all three. Change the fields at any time.

| Setting | What it is |
|---|---|
| `color` | What things fade into. Use the [`Sky`](../reference.md#sky)'s horizon colour to join the sky |
| `start` | Metres in front of the camera where fog begins |
| `end` | Metres in front of the camera where nothing but the fog's colour is left |
| [`NoFog`](../reference.md#nofog) (component) | On an entity with a `Mesh3d`: the fog leaves it alone |

Fog itself is not set in Blender: the game inserts the resource. What Blender can say
is which object the fog leaves alone ([the `NoFog` property](#the-nofog-property)).

## Try changing

All of these are edits to `examples/mist/src/lib.rs` (the last one to
`examples/fog/src/lib.rs`). Run `./x pc mist --run` to look and `./x pc mist --test`
for the checks; `git checkout examples/mist` puts the file back.

| Change | What you see | What the checks report |
|---|---|---|
| Never insert the fog: `if step == FOG_ON {` becomes `if step == u32::MAX {` | Every post is the same red, to the last one, and the ground ends in a hard edge against the sky (first pair of pictures) | 12 passed, 5 failed: "each post further into the fog is nearer the fog's colour", "a post in the fog is its own colour and the fog's, mixed by its distance", "a post beyond the fog's end is the fog's colour and nothing else", "the ground beyond the fog's end is the fog's colour too", "a shadow beyond the fog's end has gone with the ground it lay on" |
| A nearer end: `const END: f32 = 30.0;` becomes `20.0` | The fog closes in: the posts at 24, 28 and 34 metres are gone, the one at 20 is almost gone (second pair). The program prints the post at 12 m as (148, 90, 84) instead of (144, 72, 62) | 15 passed, 2 failed: "each post further into the fog is nearer the fog's colour" (two posts are now both all fog) and "a post in the fog is its own colour and the fog's, mixed by its distance" |
| Take `NoFog` off the beacon: `commands.spawn((beacon, Transform::from_translation(BEACON)));` | The yellow beacon, 24 metres away, fades to a pale ghost like the posts beside it (third pair) | 16 passed, 1 failed: "a mesh with NoFog keeps its colour at any distance" |
| Give the sky another horizon than the fog's colour (the second and third colour of `Sky::new`) | A seam where the faded ground meets the sky | 16 passed, 1 failed: "and so is the sky at the horizon: the two join" |
| Start greater than end: `Fog::new(MIST, END, START)` | No fading at all: a hard edge 8 metres away, everything beyond it the fog's colour. The posts at 4 and 8 m keep their red, all others are (168, 178, 190) | 15 passed, 2 failed: "each post further into the fog is nearer the fog's colour", "a post in the fog is its own colour and the fog's, mixed by its distance" |
| The ground as one piece: `for row in 0..=1u16` and `let z = -1.0 - 80.0 * row as f32;` | The ground is milky from the camera's feet on ([pictures above](#cut-long-surfaces-into-pieces)); the posts are unchanged | 14 passed, 3 failed: "the ground beyond the fog's end is the fog's colour too", "the ground at the camera's feet, cut on the CPU, is as it was", "a shadow beyond the fog's end has gone with the ground it lay on" |
| In `examples/fog`: delete the line `FOG_OFF => commands.remove_resource::<Fog>(),` | The thick lilac fog stays where the show should have a moment without fog | 10 passed, 1 failed: "with the fog taken out, every block is as it was before" |
| In `examples/fog`: the wide fog ends at 60 instead of 95 metres (`WIDE`'s last number) | Four blocks instead of one are all fog in the first fogged look; the program prints "blocks before / in / beyond the fog [3, 2, 4]" instead of [3, 5, 1] | All 11 checks still pass: they work the expected colours out from the same constants |

![The mist scene with fog: the posts fade, the ground melts into the sky](../images/effects/mist.png)
![The same scene without fog: all posts are red and the ground ends in a hard edge](../images/effects/mist-no-fog.png)
*Fog on (above) and never switched on (below).*

![The mist scene with the fog's end at 30 metres](../images/effects/mist.png)
![The same with the fog's end at 20 metres: only five posts can be seen and the ground fades sooner](../images/effects/mist-end-20.png)
*The fog's end at 30 metres (above) and at 20 (below).*

![The mist scene: the yellow beacon is bright](../images/effects/mist.png)
![The same without NoFog on the beacon: it is a pale shape in the mist](../images/effects/mist-beacon-fogged.png)
*The beacon with `NoFog` (above) and without (below).*

## Common mistakes

- **A hard line where the ground meets the sky**: the fog's colour is not the sky's
  horizon colour, or the `ClearColor` is a third one. Use one constant for all three,
  as `mist` does.
- **The floor is fogged wrongly, with fog right at the camera's feet**: the floor is a
  few very long triangles. Cut it every few metres
  ([above](#cut-long-surfaces-into-pieces)).
- **Things pop out of sight while still visible**: the camera's `far` is nearer than
  the fog's `end`. Put `far` at the fog's end or a little beyond.
- **Everything is the fog's colour**: `end` is nearer than the nearest thing, or `start`
  is greater than `end` (then there is no mixing at all: a hard edge at `end`).
- **The beacon fades although the object has `NoFog` in Blender**: the property is on
  the mesh data, the material or the collection instead of the object, or the exporter's
  **Include → Custom Properties** is off ([the `NoFog` property](#the-nofog-property)).
- **Text, sprites or the sky do not fade**: they never do. Only meshes are fogged.
- **Near things are one step darker with fog on**: a fog value of 255 is 255 parts in
  256 of the own colour ([How it works](#how-it-works)). It is at most one step.

## Used in

Every example in which `Fog` or `NoFog` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `Fog` at `examples/city/src/lib.rs` line 134 | Ends where the draw distance does, and moves with it |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Fog` at `examples/draw-distance/src/measure.rs` line 137 | The timing run for the console puts the fog on and off at each distance |
| [`fog`](#the-fog-example) | `Fog` at `examples/fog/src/lib.rs` line 136 | Inserts a wide fog, replaces it by a thick one, removes it, and puts it back under coloured lights |
| [`mist`](#the-mist-example) | `Fog` at `examples/mist/src/lib.rs` line 233; `NoFog` at line 166 | Fog from 8 to 30 metres in the sky's horizon colour; the beacon carries `NoFog` |
| [`surfaces`](../effects.md#the-surfaces-example) | `Fog` at `examples/surfaces/src/lib.rs` line 176; `NoFog` at line 206 | Fog from 10 to 30 metres; reads which objects of the level got `NoFog` from Blender's property |
| [`vu1test`](../measuring/pictures.md#the-vu1test-example) | `Fog` at `examples/vu1test/src/lib.rs` line 252 | Not the resource: the graphics crate's own `Fog`, to compare the vector unit's fog programs with their references |

## What fog costs

Console status: **passed on a console**, in `fog` and `mist` (27 December 2026).

| | Per fogged triangle | State |
|---|---|---|
| PC and web | nothing you would notice | works today |
| Console | the vector unit: 73 cycles a triangle instead of 70 (one white light or baked), 85 instead of 82 (coloured lights), on a model of the vector unit. Measured: 187 triangles took 1.29 ms of 3D work with fog and 1.18 without | passed, in `fog` |

A game without the `Fog` resource runs the code it ran before: same programs, same
packets, same speed, and its program does not carry the fog programs.

The vector unit runs fogged meshes with two more programs (`mesh_fog.vsm`, `mesh_lit_fog.vsm`,
1.8 KB together). The first frame with fog loads them, behind the two it always has; until
then (one frame) fogged meshes are drawn by the main CPU. They are assembled, and on a PC the
engine's tests run their bytes on a model of the vector unit and find them equal to their Rust
references word for word. On a console `vu1test` found the same.

Limits:

- The fog is a straight line over depth, worked out at the corners of triangles.
- The `Sky`, the `ClearColor` and everything 2D are not fogged.
- One fog for the whole picture: there is no fog per camera or per region.

## The `NoFog` property

### What it does

The game's fog leaves the object alone: it keeps its own colour at any distance. For a
beacon, a far light or a sign that must stay readable, and for a sky dome or far
mountains that are modelled as meshes.

### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: select the object, open
the Object tab of the Properties editor (the orange square), panel **Custom
Properties**, button **New**; then the gear beside the new property to name it `NoFog`.
Any type Blender offers will do (a number, a checkbox, text), because only the
property's presence counts. A property on a collection, on the mesh data or on a
material is not carried over.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](../images/blender/properties-trigger.png)
*Where custom properties are in Blender (shown on another object, a trigger): the
Object tab, panel **Custom Properties**. `NoFog`, `ScrollU`, `ScrollV` and `Blend` are
added in the same panel.*

The exporter must have **Include → Custom Properties** on, or no property arrives
([Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) has all of the exporter's
settings):

![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](../images/blender/exporter.png)
*The collection's glTF exporter, with **Custom Properties** ticked under Include.*

### Value and default

| | |
|---|---|
| Value | A [switch](../blender-properties.md#switches-on-and-off): a ticked box. Unticked, 0 or `off` is as if the property were not there |
| Default | Not there: the object is fogged like the rest |

### What it becomes in the game

The component [`NoFog`](../reference.md#nofog) on each drawn part of the object (an object
with several materials is several drawn parts; each gets it). It does something only in
a game that has a [`Fog`](../reference.md#fog) resource
([Fog by distance](#fog-by-distance)).

### Example

In `examples/surfaces` the level `assets/levels/LVL_Surfaces.glb` has two posts of the
same mesh, 24 metres away. The object `Beacon` has the property, `Twin` has not:

```text
NoFog = 1
```

The level is written by a script in place of Blender, and these are its lines:

From `examples/surfaces/make-assets.py`, lines 39-162:

```python
NO_FOG_OF_BEACON = 1
# ...
    ("Beacon", "Post", (0.8, 0.0, -24.0), {"NoFog": NO_FOG_OF_BEACON}),
    ("Twin", "Post", (3.2, 0.0, -24.0), {}),
```

(Each line is a name, a mesh, a place and the custom properties, which the script writes
into the file exactly where Blender's exporter does.)

### The same from code

For a mesh spawned in code, put the component beside the `Mesh3d`:

From `examples/mist/src/lib.rs`, line 166:

```rust
    commands.spawn((beacon, NoFog, Transform::from_translation(BEACON)));
```

### What the converter and the loader do

1. **Export** (Blender): the glTF exporter writes an object's custom properties into the
   file as that node's `extras`: `"extras": {"NoFog": 1}`.
2. **Build** (`./x pc`, `./x web`, `./x ps2`): `tools/assets.py` runs the converter,
   `tools/gltf2scene.py`. Its function `properties_of` writes every property of an
   object into the scene file (`LVL_Surfaces.scn`) as a name and a value: a number, or
   text. A checkbox becomes the number 1 or 0. It does not look at the name `NoFog` and
   prints nothing for it.
3. **Load** (`Scenes::load_level`, when the game asks for the level): `parse` in
   `crates/bevy_ps2/src/scene.rs` reads the pairs back into each object's list of
   properties.
4. **Spawn** (`Scenes::spawn`): `Scenes::spawn_under` in the same file asks, for every
   object, whether any of its properties is named `NoFog`
   (`object.properties.iter().any(|(key, _)| key == "NoFog")`), and if so inserts the
   `NoFog` component on every entity that draws a part of the object. The value is never
   read.

Every property is also kept, with its value, in the object's
[`Properties`](../reference.md#properties) component, for the game's own systems.

### Try changing

Edits to `examples/surfaces/make-assets.py`; after each, run the script
(`python3 examples/surfaces/make-assets.py`) and then `./x pc surfaces --run`. Each
object's label on screen (`NOFOG` or `FOGGED`) is made from the component it really got.

| Change | What you see | What the checks report |
|---|---|---|
| Missing: `{"NoFog": NO_FOG_OF_BEACON}` becomes `{}` | `Beacon` fades exactly like `Twin`, to (193, 181, 142) instead of its own (250, 190, 40); its label reads `FOGGED` (pictures below) | 17 passed, 4 failed: "NoFog = 1: Beacon carries NoFog", "objects without the properties got none of the components", "Beacon, with NoFog, has exactly the colour it had without fog", "a hundred frames into the fog Beacon still has its colour, and Twin has not" |
| Zero: `NO_FOG_OF_BEACON = 0` | Off is the same as not there: `Beacon` fades like `Twin`, as in the row above | The same 4 checks fail; 17 pass |
| Text instead of a number: `NO_FOG_OF_BEACON = "yes"` | Nothing changes: `Beacon` keeps its colour, its label reads `NOFOG` | The checks about `NoFog` all pass |
| A negative number | The same: any number but 0 is on | All 21 pass |
| Another spelling of the name (`nofog`, `No Fog`) | The object is fogged: the name is compared exactly | With `nofog`, the same 4 fail; 17 pass |
| On an object that draws nothing (an empty, a light, a camera) | Nothing: the component goes on the entities that draw the object's parts, and such an object has none | (Read from `Scenes::spawn_under`) |
| Together with `Blend`: `{"NoFog": NO_FOG_OF_BEACON, "Blend": "add"}` on `Beacon` | The post is added to what is behind it and turns almost white, (255, 255, 230), and the fog still leaves it alone: the two properties work side by side (last picture) | "without fog Beacon and Twin both show the post's own colour" and "objects without the properties got none of the components" fail; "Beacon, with NoFog, has exactly the colour it had without fog" still passes |

![The surfaces yard: the left post is bright yellow and labelled NOFOG](../images/effects/surfaces.png)
![The same without the property: both posts are pale and labelled FOGGED](../images/effects/surfaces-beacon-fogged.png)
*`Beacon` with `NoFog` = 1 (above) and with the property removed (below).*

![The yard with Beacon also given Blend add: the left post is nearly white](../images/effects/surfaces-combined.png)
*`Beacon` with `NoFog` and `Blend` = `add` together (in this picture the water also has
a `ScrollV`, see [the `ScrollU` property](moving-textures.md#the-scrollu-property)).*

### Common mistakes

- **The object fades although it has the property**: the property is on the mesh data,
  the material or the collection (it must be on the object), it is spelled otherwise
  (`nofog`, `No Fog`: the name must be exactly `NoFog`), or the exporter's **Include →
  Custom Properties** is off.
- **Unticking the checkbox does not switch it off**: the value is not read. Delete the
  property.
- **Nothing changes at all**: the game has no `Fog` resource, so there is nothing to be
  left out of.

### Used in

Every example in which `"NoFog"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`surfaces`](../effects.md#the-surfaces-example) | `"NoFog"` at `examples/surfaces/make-assets.py` line 161 | On the far post `Beacon`, which keeps its yellow in the fog while its twin fades |

[`mist`](#the-mist-example) puts the `NoFog` component on a mesh in code and checks that
it keeps its colour.

### Limits and messages

- Console status: built for the console, not run on one yet: only `surfaces` sets it. `NoFog`
  in code passed there, in `mist`.
- The converter prints nothing for it: the property travels as a plain number or text.
- It works on meshes only. A light, a camera or an empty with `NoFog` draws nothing, so
  there is nothing to leave out; the property is still kept in its `Properties`.
- The exporter must have **Include → Custom Properties** on, or it does not arrive.

## The `mist` example

### What it shows

Fog by distance and a moving texture: posts receding into mist that joins the sky's
horizon, a beacon the fog leaves alone, and a pond whose texture slides. It is the
example to copy fog from: everything is in one file and made in code.

![Red posts in a row fade into grey mist; a thin yellow beacon on the left stays bright; a coloured pond lies in front](../images/examples/mist.png)
*`mist`: eight posts from 4 to 34 metres, fog from 8 to 30. The pond's texture is a
test picture whose every texel has its own colour, so that the checks can read which
one is under a pixel.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc mist --run` |
| In a browser | `./x web mist --run` |
| On a console | `./x ps2 mist --release --run` |
| Its checks | `./x pc mist --test`, `./x web mist --test`, `./x ps2 mist --release --test` |

### Controls

None: it runs by itself. The program reads no button and no stick, so neither the
controller nor the keys that stand in for it on a PC (W A S D, the mouse, Space and the
rest of [the fixed layout](../input.md#keyboard-and-mouse)) do anything. For the first
eleven frames there is no fog; then the fog is on for good. For about a second the
pond's texture races and jumps (the checks at work), then it flows slowly.

### Its assets

None: everything is made in code. The posts and the beacon are `Mesh::cuboid`, the
ground and the pond are `Mesh::new` with corners and triangles written out, and the
pond's texture is 256 numbers worked out in a loop and handed to
`display.load_texture`. To change any of it, change `setup`.

### A tour of the source

Everything is in `examples/mist/src/lib.rs`; `src/main.rs` only calls it. In reading
order:

**1. The `App`.** What is registered, and when it runs:

From `examples/mist/src/lib.rs`, lines 107-120:

```rust
fn main() {
    println!("mist");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(MIST))
        .insert_resource(Sky::new(OVERHEAD, MIST, MIST))
        // Coloured lighting for the posts; the ground, the pond and the beacon are baked.
        .insert_resource(Ambient::new(Color(235, 235, 245), Color(120, 120, 110)))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, script)
        .add_systems(bevy_app::First, checks)
        .run();
}
```

- `Ps2Plugin` is the engine. The three resources are the picture's background: the
  clear colour and the sky's horizon are the fog's colour
  ([Make the horizon join](#make-the-horizon-join)), and `Ambient` lights the posts.
- `Story` is the example's own notebook: the frame it is at and what the checks saw.
- `setup` runs once, in `Startup`. `script` runs every frame in `Update`. `checks` runs
  every frame in `First`, the earliest schedule of a frame: there it sees the finished
  picture of the frame before.
- There is no `Fog` here. `script` inserts it later, so that the checks can first look
  at the scene without fog.

**2. `setup`** spawns the camera, the ground in pieces
([quoted above](#cut-long-surfaces-into-pieces)), the posts, the beacon with `NoFog`
([quoted above](#leave-something-out)) and the pond. The posts:

From `examples/mist/src/lib.rs`, lines 147-161:

```rust
    // The posts, lit; the last one has a shadow, which the mist must hide with it.
    let post = meshes.add(Mesh::cuboid(POST));
    for (i, distance) in POSTS.into_iter().enumerate() {
        let mut entity = commands.spawn((
            Mesh3d::new(post, POST_COLOUR),
            Transform::from_xyz(POST_X, POST.y / 2.0, -distance),
        ));
        if i == POSTS.len() - 1 {
            entity.insert(BlobShadow {
                ground: Some(0.0),
                reach: 100.0,
                ..BlobShadow::new(1.2)
            });
        }
    }
```

One mesh (`post`) is used for all eight posts and for the beacon. Nothing on a post
says "fog": fog is the default for every mesh once the resource is there. The last post
gets a round shadow on the ground ([Blob shadows](../lighting/shadows-and-sky.md#blob-shadows)) so that
the checks can see that the shadow fades with the ground it lies on.

The pond is a square of two triangles with a texture and a `UvScroll`; it is walked
through in [Textures that move](moving-textures.md#a-mesh-with-a-repeating-texture).

**3. `script`**, every frame: at frame 11 it inserts the fog
([quoted above](#switch-it-on)); from frame 40 it stops the pond's texture and places
it by hand, a step a frame; after the last check it lets the water flow slowly
([Or place the texture yourself](moving-textures.md#or-place-the-texture-yourself) quotes it).

**4. What plays by itself.** All of it: `script` is driven by the frame count alone.
There is nothing to take over.

**5. `checks`.** It does nothing unless the program runs as a test
(`bevy_ps2::self_play()`), so in a window you only see the show. At frame 10 it reads
pixels without fog, at frame 20 with fog, then one a frame while the pond is placed by
hand. To find the pixel of a place in the world it does the camera's arithmetic itself:

From `examples/mist/src/lib.rs`, lines 250-261:

```rust
/// Where a point of the world is on screen: the camera looks straight along −z.
fn on_screen(display: &Display, point: Vec3) -> (u32, u32) {
    let half = FOV.to_radians() / 2.0;
    let zoom = ps2_rt::float::cos(half) / ps2_rt::float::sin(half);
    let (half_w, half_h) = (
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    let p = point - EYE;
    let (x, y) = (p.x * zoom / (4.0 / 3.0) / -p.z, p.y * zoom / -p.z);
    ((half_w + x * half_w) as u32, (half_h - y * half_h) as u32)
}
```

and it works out what the fog should have made of a post with the graphics crate's own
line and the chip's mix, the same arithmetic as in [How it works](#how-it-works):

From `examples/mist/src/lib.rs`, lines 381-400:

```rust
        let fog = ps2_gs::vu1::Fog {
            color: [MIST.0, MIST.1, MIST.2],
            start: START,
            end: END,
        };
        let mixed = |colour: u32, f: u32| {
            (0..3)
                .map(|i| {
                    let (own, fog) = (colour >> (8 * i) & 0xFF, mist >> (8 * i) & 0xFF);
                    ((own * f + fog * (256 - f)) >> 8) << (8 * i)
                })
                .sum::<u32>()
        };
        t.check(
            "a post in the fog is its own colour and the fog's, mixed by its distance",
            (2..POSTS.len() - 1).all(|i| {
                let f = fog.at(POSTS[i] - front) as u32;
                f > 0 && f < 255 && within(posts[i], mixed(clear.posts[i], f), 3)
            }),
        );
```

`fog.at(depth)` is the fog value (255 to 0) at a depth; `mixed` is the chip's formula
for the three colour channels; `within(a, b, 3)` allows three steps of colour, because
the chip steps the fog value across a triangle in its own small steps.

### What it checks

17 checks (`./x pc mist --test`); the program prints each with `ok` or `FAIL`:

- without fog every post has the same colour, and it is not the mist's
- posts nearer than the fog's start look as they do without it
- each post further into the fog is nearer the fog's colour
- a post in the fog is its own colour and the fog's, mixed by its distance
- a post beyond the fog's end is the fog's colour and nothing else
- the ground beyond the fog's end is the fog's colour too
- and so is the sky at the horizon: the two join
- the ground at the camera's feet, cut on the CPU, is as it was
- a mesh with NoFog keeps its colour at any distance
- the sky is not fogged
- a shadow beyond the fog's end has gone with the ground it lay on
- a texture moved by its speed stays within one turn
- moved by its speed, the texture started over at least twice and kept moving
- a sixteenth of a turn across moves the picture one texel, past a whole turn too
- a quarter turn down moves it four rows, and a whole turn is no move at all
- an offset written as a quarter turn backwards is kept as three quarters
- the rest of the pond moved with it

What they prove:

- **The first one** is the ground the others stand on: without fog distance changes
  nothing, so any difference later is the fog's doing.
- **The next four** prove the line: nothing before `start`, more fog with every post, a
  mix that is exactly the chip's formula for the post's depth, and nothing but fog from
  `end` on.
- **The ground and the sky** prove the join: far ground is exactly the fog's colour and
  the sky at the horizon is within four steps of it.
- **The ground at the camera's feet** is a triangle that crosses the edge of the view,
  which the main CPU cuts instead of the vector unit: that path fogs the same way.
- **`NoFog`, the sky, the shadow**: the beacon has exactly the colour it had without fog
  (and exactly `BEACON_COLOUR`), the sky is untouched, and a shadow beyond the fog's end
  is gone with its ground.
- **The last six** are about the pond: see [Textures that move](moving-textures.md#textures-that-move).
  The offset stays within 0..1 and starts over; a step of a sixteenth of a turn moves
  the picture exactly one of its 16 texels; a whole turn changes nothing; −0.25 is kept
  as 0.75; and a second pixel proves that the whole picture moved.

The program also prints a checksum of its picture. It is the software model's (0xcc39bd58); a
console's is another one (0xf58a2089), because the chip's fog is not exactly the model's.

### Ideas to change

Edits to `examples/mist/src/lib.rs`; `git checkout examples/mist` puts it back. More
are under [Try changing](#try-changing) (fog) and
[Try changing](moving-textures.md#try-changing) (the pond).

| Change | What happens |
|---|---|
| A slower pond: `UvScroll::new(Vec2::new(3.0, 0.0))` becomes `Vec2::new(0.5, 0.0)` | The picture slides gently for the first 40 frames instead of racing. 16 passed, 1 failed: "moved by its speed, the texture started over at least twice and kept moving" (at half a turn a second it does not get round twice in time) |
| No repeat: add `pond.repeat = false;` under `pond.unlit = true;` | The texture no longer starts over: once it has slid off, the pond shows its last column smeared into stripes (picture below). 13 passed, 4 failed: "a sixteenth of a turn across moves the picture one texel, past a whole turn too", "a quarter turn down moves it four rows, and a whole turn is no move at all", "an offset written as a quarter turn backwards is kept as three quarters", "the rest of the pond moved with it" |
| Another flow at the end: `UvScroll::new(Vec2::new(0.15, 0.05))` becomes `Vec2::new(0.0, 1.0)` | Once the checks are done the water runs straight away from the camera, one whole picture a second. All 17 checks still pass: the line runs after the last of them (read from `script` and `checks`) |
| A sky that does not match: `Sky::new(OVERHEAD, MIST, MIST)` with another second and third colour | A seam at the horizon. 16 passed, 1 failed: "and so is the sky at the horizon: the two join" |
| A nearer fog: `const END: f32 = 30.0;` becomes `20.0` | See [Try changing](#try-changing): 15 passed, 2 failed |

![The mist scene with repeat off: the pond shows stripes of one colour each instead of its squares](../images/effects/mist-no-repeat.png)
*The pond with `repeat` off, after its texture has slid out: the edge texels are
stretched over the whole pond.*

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 206 |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 497 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 110 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 277 |
| [Fog by distance](fog.md) | `Fog` at `src/lib.rs` line 233; `NoFog` at line 166 |
| [Textures that move](moving-textures.md) | `UvScroll` at `src/lib.rs` line 200 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 281 |
| [Baked light](../lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 144 |
| [Coloured lights for what moves](../lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 114 |
| [Blob shadows](../lighting/shadows-and-sky.md#blob-shadows) | `BlobShadow` at `src/lib.rs` line 155 |
| [A sky](../lighting/shadows-and-sky.md#a-sky) | `Sky` at `src/lib.rs` line 112 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 143; `Camera3d` at line 124 |
| [Materials](../models/materials.md) | `.textured` at `src/lib.rs` line 193; `.unlit` at line 144 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 85 |
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`BlobShadow`](../reference.md#blobshadow), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`Fog`](../reference.md#fog),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`NoFog`](../reference.md#nofog), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sky`](../reference.md#sky), [`Text`](../reference.md#text),
  [`UvScroll`](../reference.md#uvscroll). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 17 of 17 checks. Its picture is not exactly a PC's:
checksum 0xf58a2089 there, 0xcc39bd58 on a PC.

### Files

`examples/mist/src/lib.rs` is the whole program; `examples/mist/src/main.rs` starts it.

### See also

- [`fog`](#the-fog-example): the same fog over 100 metres, changed while it runs.
- [`surfaces`](../effects.md#the-surfaces-example): `NoFog` and moving textures set from Blender.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## The `fog` example

### What it shows

Fog by distance over a world-sized view: nine blocks out to 100 metres in a fog from 45 to
95 metres, then a thick one from 10 to 40 in another colour, then none, then under
coloured lights. Each block's colour is checked against the graphics chip's mix. Where
`mist` is a scene to copy, `fog` is the proof that any start, end and colour work, and
that fog can be changed and removed while a game runs.

![Nine orange blocks in a fan on a green ground; the far ones on the right fade to pale grey](../images/effects/fog-wide.png)
*`fog`, 18 frames in: the fog from 45 to 95 metres. The blocks stand at 5, 20, 40, 50,
60, 70, 80, 90 and 99.5 metres, left to right, each bigger the further it is, so that
all cover about the same part of the screen.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc fog --run` |
| In a browser | `./x web fog --run` |
| On a console | `./x ps2 fog --release --run` |
| Its checks | `./x pc fog --test`, `./x web fog --test`, `./x ps2 fog --release --test` |

### Controls

Nothing to steer: the show plays by itself and reads no button, on the controller or on
the PC's keys. It is over in a second: ten frames each without fog, in the wide fog, in
the thick fog and without fog again, and from then on the thick fog under coloured
lights, which is what stays on screen.

### Its assets

None: everything is made in code. The blocks are one `Mesh::cuboid` spawned nine times
at nine sizes; the ground is cut in pieces of 4 metres as in `mist`.

### A tour of the source

`examples/fog/src/lib.rs`, in reading order.

**1. The `App`:** the plugin, a dark blue clear colour (not the fog's: this example has
no sky to join), the example's `Story`, and three systems.

From `examples/fog/src/lib.rs`, lines 77-84:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, script)
        .add_systems(bevy_app::First, checks)
        .run();
```

**2. `setup`** (once): the camera, which sees to `FAR` = 100 metres; the ground; and
the blocks.

From `examples/fog/src/lib.rs`, lines 87-91:

```rust
/// Where block `i` stands: fanned out across the screen from left to right.
fn block_at(i: usize) -> Vec3 {
    let d = DISTANCES[i];
    Vec3::new(d * (-0.5 + 0.11 * i as f32), EYE.y, -d)
}
```

From `examples/fog/src/lib.rs`, lines 121-127:

```rust
    let block = meshes.add(Mesh::cuboid(Vec3::ONE));
    for (i, distance) in DISTANCES.into_iter().enumerate() {
        commands.spawn((
            Mesh3d::new(block, BLOCK_COLOUR),
            Transform::from_translation(block_at(i)).with_scale(Vec3::splat(distance * SIZE)),
        ));
    }
```

A block's sideways place and its size both grow with its distance, so on screen the
blocks are a row of equal squares, and the only thing that tells a far one from a near
one is the fog. All fronts face the camera, so the light gives them all one colour.

**3. `script`** (every frame) is the whole use of fog: insert, replace, remove, insert
again. It is quoted in [Change it, and take it out again](#change-it-and-take-it-out-again).

**4. What plays by itself:** everything; `story.step` counts frames and `script` acts at
frames 11, 21, 31 and 41.

**5. `checks`** (every frame, in `First`; only when run as a test) looks at frames 10,
20, 30, 40 and 50, each nine frames after a change. It reads the middle of every block's
front. The two fogged looks share one function, which sorts the blocks by their fog
value into before, in and beyond the fog, and checks each group:

From `examples/fog/src/lib.rs`, lines 209-225:

```rust
    // The depth of each block's front, which is what fog is measured by.
    let depth = |i: usize| DISTANCES[i] - DISTANCES[i] * SIZE / 2.0;
    let (mut before, mut inside, mut beyond) = (true, true, true);
    let mut fewer = true;
    let mut counted = [0; 3];
    for i in 0..DISTANCES.len() {
        let f = gs.at(depth(i)) as u32;
        if f == 255 {
            counted[0] += 1;
            // (Not exactly the same: with fog switched on, "no fog" is 255 parts in 256.)
            before &= within(blocks[i], clear[i], 1);
        } else if f == 0 {
            counted[2] += 1;
            beyond &= blocks[i] == colour;
        } else {
            counted[1] += 1;
            let want = mixed(clear[i], colour, f);
```

Because the expected colours are worked out from the constants `WIDE` and `THICK`, the
checks follow when you change those numbers.

### What it checks

11 checks in a run on a PC (`./x pc fog --test`); the program prints each with `ok` or
`FAIL`:

- without fog every block's front has the same colour, near or far
- the fog from 45 to 95 metres: blocks nearer than its start look as without it
- the fog from 45 to 95 metres: each block further into it is nearer its colour
- the fog from 45 to 95 metres: a block in it is its own colour and the fog's, mixed by
  its distance
- the fog from 45 to 95 metres: a block beyond its end is its colour and nothing else
- the fog from 10 to 40 metres: blocks nearer than its start look as without it
- the fog from 10 to 40 metres: each block further into it is nearer its colour
- the fog from 10 to 40 metres: a block in it is its own colour and the fog's, mixed by
  its distance
- the fog from 10 to 40 metres: a block beyond its end is its colour and nothing else
- with the fog taken out, every block is as it was before
- under coloured lights: a block before the fog is not its colour, one in it is mixed, one
  beyond is its colour

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

What they prove:

- **Without fog**: distance alone changes no colour, out to the camera's far end.
- **The two groups of four**: the same four facts as in `mist` (nothing before the
  start, more with distance, the chip's mix in between, only fog beyond the end), for
  two different fogs. The second group proves that inserting a `Fog` again replaces the
  first: other distances, another colour, the next frame.
- **Taken out**: after `remove_resource` every block is exactly, to the last bit, what
  it was before any fog. Nothing is left switched on.
- **Under coloured lights**: fog also works on meshes lit by `Ambient` (on a console
  that is the second fog program, `mesh_lit_fog`), and a fog inserted after a removal
  works again.

### Ideas to change

Edits to `examples/fog/src/lib.rs`; `git checkout examples/fog` puts it back.

| Change | What happens |
|---|---|
| The wide fog ends sooner: `WIDE`'s `95.0` becomes `60.0` | The blocks from 60 metres on are all fog; the program prints "blocks before / in / beyond the fog [3, 2, 4]". All 11 checks still pass, though their names still say "45 to 95": the expected colours come from the constant |
| Do not put the fog back under the lights: delete the line `commands.insert_resource(fog_of(THICK));` in the `LIGHTS_ON` arm | The show ends with nine blocks of one colour under the coloured lights, and no fog. 10 passed, 1 failed: "under coloured lights: a block before the fog is not its colour, one in it is mixed, one beyond is its colour" |
| A camera that sees less far than the fog reaches: `const FAR: f32 = 100.0;` becomes `60.0` | The four blocks from 70 metres on are not drawn at all: the dark blue background shows where they stood, fog or no fog. 5 passed, 6 failed, among them "without fog every block's front has the same colour, near or far" and "the fog from 45 to 95 metres: a block beyond its end is its colour and nothing else" |
| Never take the fog out: delete the line `FOG_OFF => commands.remove_resource::<Fog>(),` | The thick fog stays through the look that expects none. 10 passed, 1 failed: "with the fog taken out, every block is as it was before" |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 131 |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 329 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 78 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 259 |
| [Fog by distance](fog.md) | `Fog` at `src/lib.rs` line 136 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 260 |
| [Baked light](../lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 116 |
| [Coloured lights for what moves](../lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 148 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 115; `Camera3d` at line 95 |
| [Materials](../models/materials.md) | `.unlit` at `src/lib.rs` line 116 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 70 |
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`Fog`](../reference.md#fog), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 11 of 11 checks; its picture is not exactly a PC's
(checksum 0x619d5df7 there, 0x6f0844ce on a PC). `console-todo/fog.md` lists what is still to
be measured and looked at.

### Files

`examples/fog/src/lib.rs` is the whole program; `examples/fog/src/main.rs` starts it.

### See also

- [`mist`](#the-mist-example): fog with a sky, a beacon and a pond, the scene to copy.
- [`vu1test`](../measuring/pictures.md#the-vu1test-example) compares the vector unit's fog programs
  with their references on a console.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
