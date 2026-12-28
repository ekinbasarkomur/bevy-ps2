# Models, materials and copies

This is the first chapter on 3D. It starts from the least a 3D picture needs (a shape, a
camera to look through and a light) and builds up to what most games add next: how the
shape looks, flat pictures that face the camera, hundreds of copies of one shape, and
hiding things.

Each is a component (or, for the light, one resource) of its own: add the ones you
want. A game that adds none of the last three has no code for them and pays nothing.

![A red cube in front of a larger blue one, four small yellow cubes turned differently around them, and white text below](images/examples/cubes.png)
*The `cubes` example, the first 3D program of the book: seven boxes, a camera, a light,
and a line of text drawn over them.*

**In this chapter**

| Part | What you add | Its example |
|---|---|---|
| [3D meshes, a camera and a light](#3d-meshes-a-camera-and-a-light) | a `Mesh` in `Meshes`, a `Mesh3d`, a `Camera3d`; the `Light` resource is there already | [`cubes`](#the-cubes-example) |
| [Materials](models/materials.md#materials) | the fields of the `Mesh3d`: colour, texture, shading, alpha | [`models`](models/materials.md#the-models-example) |
| [Billboards](models/billboards-and-copies.md#billboards) | a `Billboard` | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh) | an `Instances`, or `Mesh::repeated` | [`extras`](models/billboards-and-copies.md#the-extras-example) |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` | [`walker`](characters.md#the-walker-example) |

Words used all through the chapter. A **mesh** is a shape made of triangles; a triangle's
three points are its **corners**. An **entity** is one thing of the game, a
**component** is a value attached to an entity, a **resource** is one value for the
whole game, and a **system** is a function the engine calls every frame
([Bevy in brief](bevy-in-brief.md) explains all four). A **texture** is a picture laid
over a mesh. The **graphics chip** is the part of the console that paints triangles
pixel by pixel, and the **vector unit** is the small processor that works out where
each corner lands on the screen ([glossary](glossary.md)). On a PC and in a browser a
software model of the graphics chip draws the same picture.

Models are usually not typed in as numbers but made in Blender. How to make and export
them is a chapter of its own, [From Blender to the PS2](BLENDER.md); this chapter says
only [what such a model is once it is loaded](#a-model-from-blender-once-it-is-loaded):
the same `Mesh3d`s you are about to meet.

**Console status of the whole chapter.** Meshes, the camera, the light and materials have
**run on a real PlayStation 2** (`cubes` and `models` passed there), and since 27 December
2026 so have billboards, `Instances` and `Mesh::repeated` (`extras`) and `Hidden` (`walker`).
Every cost below that is not marked as measured is worked out, not measured.

## 3D meshes, a camera and a light

A 3D picture needs three things: something to look at, a point to look from, and light,
because a shape lit evenly from all sides is a flat patch of one colour. In this engine
they are:

- a [`Mesh`](reference.md#mesh): triangles in space. It is kept in the
  [`Meshes`](reference.md#meshes) resource, and any number of entities may draw it;
- a [`Mesh3d`](reference.md#mesh3d): the component that draws one mesh at its
  entity's `Transform` (its place, rotation and scale), in a colour;
- a [`Camera3d`](reference.md#camera3d): the viewpoint. Spawning one turns 3D on,
  and with it the **depth buffer**: memory that holds, for every pixel, how far away
  the thing drawn there is, so that a near thing hides a far one whatever order they
  are drawn in;
- the [`Light`](reference.md#light) resource: one white light that shines in a
  direction, like the sun, plus some light that reaches everything. It is there without
  asking.

### The smallest 3D program

Here is the whole set-up of `cubes`, the first 3D example. First the `App`:

From `examples/cubes/src/lib.rs`, lines 33-47:

```rust
fn main() {
    println!("cubes");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        // Light shining straight along the camera's view: faces towards the camera get their full colour.
        .insert_resource(Light {
            direction: Vec3::new(0.0, 0.0, -1.0),
            ambient: 0.25,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, spin)
        .add_systems(First, checks)
        .run();
}
```

`Ps2Plugin` is the engine. `ClearColor` is what the screen is filled with before
anything is drawn. The `Light` is replaced here only because this example wants its
light to shine straight into the picture; leave those four lines out and the default
light is used. `setup` runs once, at the start:

From `examples/cubes/src/lib.rs`, lines 49-65:

```rust
fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = meshes.add(Mesh::cube(2.0));
    let big = meshes.add(Mesh::cube(6.0));
    let floor = meshes.add(Mesh::cuboid(Vec3::new(14.0, 0.2, 10.0)));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // The red cube in front, spawned (and so drawn) before the blue one behind it.
    commands.spawn((Mesh3d::new(cube, RED), Transform::from_xyz(0.0, 0.0, 0.0)));
    commands.spawn((Mesh3d::new(big, BLUE), Transform::from_xyz(0.0, 0.0, -4.0)));
    commands.spawn((
        Mesh3d::new(floor, Color(70, 110, 80)),
        Transform::from_xyz(0.0, -3.2, -2.0),
    ));
```

Line by line:

1. `Mesh::cube(2.0)` makes a cube with edges 2 units long, centred on its own origin.
   `meshes.add` keeps it and answers a [`MeshId`](reference.md#meshid): a small
   number to draw it by. The mesh itself stays in `Meshes`.
2. `Mesh::cuboid(Vec3::new(14.0, 0.2, 10.0))` is a box 14 wide, 0.2 high and 10 deep:
   a floor.
3. The camera is an entity with a `Camera3d` and a `Transform`. `from_xyz(0.0, 0.0, 8.0)`
   puts it 8 units towards the viewer; `looking_at(Vec3::ZERO, Vec3::Y)` turns it to
   look at the origin, with +y as "up".
4. `Mesh3d::new(cube, RED)` draws the mesh `cube` in red at its entity's `Transform`.
   The blue cube uses the other mesh, four units further away.

The directions are Bevy's: **+x is right, +y is up, and a camera looks along its own
−z axis**. A triangle faces you when its corners run counter-clockwise; triangles seen
from behind are not drawn. One unit is one metre in the examples.

```text
            +y (up)
             |
             |      blue cube, 6 wide, at z = -4
             |    +-----------+
             |    |           |
             |    |   +---+   |     red cube, 2 wide, at z = 0
             +----|---|   |---|-------- +x (right)
            /     |   +---+   |
           /      +-----------+
          /
        +z   the camera, at z = 8, looks along -z
```

The red cube is spawned first and so is drawn first. Without a depth buffer the blue
cube, drawn after it, would cover it. With one, each pixel keeps what is nearest: the
picture at the top of the chapter is the result, and the example's checks read that
pixel (see [the `cubes` example](#the-cubes-example)).

The same four small cubes can be drawn from one mesh, each with its own `Transform`:

From `examples/cubes/src/lib.rs`, lines 67-83:

```rust
    // Small cubes around the red one, each turned differently, to show shading.
    let turned = |x: f32, y: f32, angle: f32, axis: Vec3| {
        Transform::from_xyz(x, y, 1.5)
            .with_rotation(Quat::from_axis_angle(axis.normalize(), angle))
            .with_scale(Vec3::splat(0.5))
    };
    for (i, (x, y)) in [(-2.6f32, 1.6f32), (2.6, 1.6), (-2.6, -1.6), (2.6, -1.6)]
        .into_iter()
        .enumerate()
    {
        let axis = Vec3::new(1.0, 1.0 + i as f32, 0.5);
        commands.spawn((
            Mesh3d::new(cube, Color(240, 200, 60)),
            turned(x, y, 0.6 + 0.4 * i as f32, axis),
            Spin(axis.normalize(), 0.02 + 0.01 * i as f32),
        ));
    }
```

`cube` is the 2-unit mesh again; `with_scale(Vec3::splat(0.5))` draws it at half size,
and `with_rotation` turns it. A mesh is laid out for the console once, however many
entities draw it. `Spin` is the example's own component; the system `spin` turns every
entity that has one, by changing its `Transform`:

From `examples/cubes/src/lib.rs`, lines 90-97:

```rust
fn spin(stats: Res<FrameStats>, mut spinning: Query<(&mut Transform, &Spin)>) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    for (mut transform, spin) in &mut spinning {
        transform.rotate(Quat::from_axis_angle(spin.0, spin.1));
    }
}
```

That is all moving a mesh is: change the `Transform`, and the next frame draws it there.

### Shapes

A mesh comes from one of five places.

**Made in code from a ready shape.** `Mesh::cube(size)`, `Mesh::cuboid(size)` and
`Mesh::sphere(radius, rings, segments)`. A ball is made of flat faces: `rings` bands
from pole to pole and `segments` slices around; more of both is rounder and costs more
triangles. `models` uses 10 and 16, which is 288 triangles:

From `examples/models/src/lib.rs`, line 64:

```rust
    let ball = meshes.add(Mesh::sphere(1.6, 10, 16));
```

**Several shapes joined into one mesh**, each part in its own colour, with
`Mesh::merged`. Each part is (mesh, where to put it, its colour). One mesh costs the
console less than three (see [What it costs](#what-it-costs)), and the parts can never
come apart:

From `examples/models/src/lib.rs`, lines 66-83:

```rust
    // A signpost: a pole, a board and a cap, each its own colour, as one mesh.
    let signpost = meshes.add(Mesh::merged(&[
        (
            Mesh::cuboid(Vec3::new(0.3, 3.0, 0.3)),
            Vec3::new(0.0, 0.0, 0.0),
            Color(150, 110, 70),
        ),
        (
            Mesh::cuboid(Vec3::new(2.2, 1.0, 0.2)),
            Vec3::new(0.0, 1.0, 0.2),
            Color(240, 230, 200),
        ),
        (
            Mesh::cuboid(Vec3::new(0.5, 0.2, 0.5)),
            Vec3::new(0.0, 1.6, 0.0),
            Color(200, 60, 50),
        ),
    ]));
```

**Your own corners and triangles**, with `Mesh::new(positions, triangles)`: a list of
points, and for each triangle three numbers that say which points are its corners,
counter-clockwise seen from outside. The ramp of `bumps` is six points and four
triangles:

From `examples/bumps/src/lib.rs`, lines 284-293:

```rust
const RAMP: [Vec3; 6] = [
    Vec3::new(3.0, 0.0, -8.0),
    Vec3::new(5.0, 0.0, -8.0),
    Vec3::new(5.0, 1.5, -11.0),
    Vec3::new(3.0, 1.5, -11.0),
    Vec3::new(5.0, 0.0, -11.0),
    Vec3::new(3.0, 0.0, -11.0),
];
/// Its slope and its two sides, as corners of [`RAMP`].
const RAMP_TRIANGLES: [[u16; 3]; 4] = [[0, 1, 2], [0, 2, 3], [1, 4, 2], [0, 3, 5]];
```

From `examples/bumps/src/lib.rs`, lines 317-317:

```rust
    let ramp = meshes.add(Mesh::new(RAMP.to_vec(), RAMP_TRIANGLES.to_vec()));
```

A corner is numbered with 16 bits, so one mesh has at most 65 536 points.

**An OBJ file**, the plain-text model format every 3D program can write, loaded by
name from the game's `assets/` folder with `meshes.load_obj`. It answers a `Result`:
a missing or broken file is an [`ObjError`](reference.md#objerror), not a crash.

From `examples/assets/src/lib.rs`, line 53:

```rust
    let tree = meshes.load_obj("tree.obj");
```

Corner positions (`v`), texture coordinates (`vt`) and faces (`f`) of three or more
corners are understood; everything else in the file is skipped. The
[`assets`](assets.md#the-assets-example) example draws that tree five times.

**A scene from Blender**, which brings meshes, their materials, their places, a camera
and suns with it. That is the usual way, and the next section.

### A model from Blender, once it is loaded

A model made in Blender is exported to a `.glb` file and converted by the build into a
file the console reads quickly. [From Blender to the PS2](BLENDER.md) explains the
Blender side: collections, names, the exporter, what carries over. Here is only what
you hold in the game afterwards.

A loaded file is a **scene**: a [`SceneId`](reference.md#sceneid) kept by the
[`Scenes`](reference.md#scenes) resource. Spawning it makes one entity per Blender
object, each with a `Name`, a `Transform` and its parent, and a `Mesh3d` for each
object that has a mesh. They are ordinary `Mesh3d`s: everything in this chapter applies
to them, and a query for `&mut Mesh3d` can change them.

`extras` does both things you can do with a model. It spawns one, a rock, as it is:

From `examples/extras/src/lib.rs`, lines 285-287:

```rust
    let rock = scenes
        .spawn_prop("Rock", place, &mut commands, &mut display, &mut meshes)
        .unwrap();
```

`spawn_prop("Rock", ..)` reads `assets/props/PROP_Rock.glb` (as converted) the first
time, spawns its objects under one root entity at `place`, and answers that root. And
it takes one object's mesh out of a model without spawning it, to draw it itself:

From `examples/extras/src/lib.rs`, lines 224-227:

```rust
    let crates = scenes
        .load_prop("Crate", &mut display, &mut meshes)
        .unwrap();
    let crate_mesh = scenes.mesh_named(crates, "Crate").unwrap();
```

`mesh_named(scene, "Crate")` is the `Mesh3d` of the Blender object called `Crate`, with
its material: mesh, colour, texture and the rest. `extras` hands it to an `Instances`
(see [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh)). An object with several
materials is one `Mesh3d` per material; `mesh_named` gives the first.

### The camera

`Camera3d` has three numbers, and its `Transform` says where it is and where it looks.

From `crates/bevy_ps2/src/render3d.rs`, lines 1063-1071:

```rust
impl Default for Camera3d {
    fn default() -> Self {
        Camera3d {
            fov_degrees: 60.0,
            near: 1.0,
            far: 100.0,
        }
    }
}
```

- `fov_degrees` is the **field of view**: the angle between the top and the bottom of
  the picture. A larger angle shows more of the world and makes everything smaller.
- `near` and `far` are the nearest and farthest distance drawn, in metres. What is
  nearer than `near` or further than `far` is cut away. The depth buffer has only 16
  bits to share out between the two, so keep `far` within about 200 times `near`, or
  far surfaces flicker through each other.

To set one, name it and take the rest from the default, as `auto-lod` does:

From `examples/auto-lod/src/lib.rs`, lines 109-113:

```rust
        Camera3d {
            near: 0.5,
            far: 90.0,
            ..Default::default()
        },
```

With several cameras, the one with the highest
[`CameraPriority`](reference.md#camerapriority) is used; without any priority, the
one made first. Cameras that follow a character, sit on a rail or shake are in
[Cameras](camera.md).

### The light

The `Light` resource is one white light. `direction` is the way the light *travels*
(so a light from above has a negative y), and `ambient` is how bright a surface is that
the light does not reach, from 0 (black) to 1 (no shading at all). A face is shown in

```text
its colour  ×  ( ambient + (1 − ambient) × how squarely it faces the light )
```

where "how squarely" is 1 for a face turned straight to the light and 0 for one turned
away. In `cubes` the light shines along the camera's view, so the red cube's front
face gets exactly its own colour (220, 60, 60), which is what the first pixel check
reads. The default light comes from above and a little behind the camera:
`direction: (−0.4, −1, −0.6)`, `ambient: 0.3`.

To change the light while the game runs, change the resource: ask for
`ResMut<Light>` in a system and write its fields. There is one `Light`. Coloured
lights, several suns, lamps and shadows are in
[Light, shadows and sky](lighting.md); once a game inserts the `Ambient` resource
described there, the suns are used and this `Light` no longer is.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Camera3d::fov_degrees` | 60 | Vertical field of view; the picture is 4:3 |
| `Camera3d::near`, `far` | 1, 100 | Nearest and farthest distance drawn. Keep `far / near` under about 200 |
| `Light::direction` | (−0.4, −1, −0.6) | The direction the white light travels in |
| `Light::ambient` | 0.3 | Brightness of surfaces the light does not reach: 0 black, 1 no shading |
| `Mesh::cube(size)`, `Mesh::cuboid(Vec3)`, `Mesh::sphere(radius, rings, segments)` | | Shapes made in code |
| `Mesh::new(positions, triangles)`, `Mesh::from_obj(text)`, `meshes.load_obj(name)` | | Your own corners, or an OBJ file |
| `Mesh::merged(&[(mesh, offset, color)])` | | Several meshes as one, each part in its own colour |
| `Mesh3d::new(mesh, color)` | flat shading | `.smooth()` shades across faces; `.textured(texture)` wraps a picture over it: see [Materials](models/materials.md#materials) |
| `meshes.get(id)`, `mesh.triangle_count()` | | The mesh behind a `MeshId` (or `None` once unloaded), and how many triangles it has |

Nothing here is set in Blender as a property. A Blender level brings its own meshes,
camera and sun: see [Scenes from Blender](blender/in-the-game.md#scenes-from-blender).

### Try changing

All of these are edits to `examples/cubes/src/lib.rs`. Run `./x pc cubes --run` to look
and `./x pc cubes --test` for the checks; `git checkout examples/cubes` puts the file
back. Unchanged, all 10 checks pass and the program prints
`framebuffer crc32 = 0x97fc3c44`, the checksum of its picture.

| Change | What you see | What the checks report |
|---|---|---|
| In `main`, `direction: Vec3::new(0.0, 0.0, -1.0)` → `Vec3::new(0.0, -1.0, 0.0)` | The light comes from straight above: the floor and the tops of the small cubes are bright, the faces towards you are dark (only the `ambient` quarter of their colour) | 5 pass, 5 fail: "near cube: front face has its full colour", "near cube hides the cube drawn after it", "far cube shows beside the near one", "near cube has the expected size", "picture is identical to the reference" |
| In `main`, `ambient: 0.25` → `ambient: 1.0` | No shading at all: every face has its full colour, and the small cubes look like flat yellow shapes | 9 pass; "picture is identical to the reference" fails. The pixel checks read faces that were fully lit already |
| Swap the two lines that spawn the red and the blue cube, so that the blue one is drawn first | Nothing changes: the depth buffer decides what is in front, not the order | All 10 checks still pass, with the same checksum `0x97fc3c44` |
| Delete `.looking_at(Vec3::ZERO, Vec3::Y)` from the camera | Nothing changes: a camera that is not turned looks along −z, which is where the origin is from (0, 0, 8) | All 10 checks still pass, with the same checksum |
| The camera's `Transform::from_xyz(0.0, 0.0, 8.0)` → `from_xyz(0.0, 0.0, 12.0)` | The camera is further back: everything is smaller | 6 pass, 4 fail: "near cube hides the cube drawn after it", "far cube shows beside the near one", "near cube has the expected size", "picture is identical to the reference" |
| The red cube's `Transform::from_xyz(0.0, 0.0, 0.0)` → `from_xyz(0.0, 0.0, -9.0)` | The red cube is gone: it is behind the blue one, which hides it | 6 pass, 4 fail: "near cube: front face has its full colour", "near cube hides the cube drawn after it", "near cube has the expected size", "picture is identical to the reference" |

All six rows were run.

![The same cubes lit from above: the floor is light green, the fronts of the red and blue cubes are nearly black](images/models/cubes-light-from-above.png)
*Row 1: `direction: Vec3::new(0.0, -1.0, 0.0)`. Compare with the picture at the top of
the chapter: only the direction of the light changed.*

![The same cubes without shading: every face of the yellow cubes is the same yellow](images/models/cubes-ambient-1.png)
*Row 2: `ambient: 1.0`. Without shading the small cubes lose their shape.*

### Common mistakes

- **Nothing 3D is drawn**: there is no `Camera3d`, or the camera looks the other way. A
  camera looks along its own −z; use `.looking_at(target, Vec3::Y)` and check that the
  target is not the camera's own place.
- **A mesh is missing although it is spawned**: it is nearer than `near` or further
  than `far`, behind the camera, or its `MeshId` is stale because its mesh was unloaded
  (`Meshes::unload_since`): a `Mesh3d` with a stale id is simply not drawn.
- **A shape made with `Mesh::new` has holes, or is seen only from inside**: some
  triangles list their corners clockwise. Swap two corners of each such triangle, or set
  [`double_sided`](models/materials.md#materials) if the shape has no thickness.
- **Everything is dark**: the light travels the wrong way. `direction` is where the
  light goes, not where it comes from: a light from above is `(0, −1, 0)`.
- **Far surfaces flicker through each other**: `far / near` is too large for 16 bits of
  depth. Raise `near` first: going from 0.1 to 0.5 buys more than halving `far`.
- **A large floor slows the frame**: a mesh that reaches the near distance or the edge
  of what the graphics chip can draw is also looked through on the main CPU, which cuts
  the triangles that cross it. Do not divide the ground under the camera into more
  triangles than it needs.
- **The program stops with "one colour per triangle" (or "per position")**: a list
  given to `with_face_colors`, `with_corner_colors`, `with_uvs` or `with_normals` has
  the wrong length.

### Used in

Every example in which `Mesh3d`, `Camera3d` or `Light` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `Mesh3d` at `examples/actors/src/lib.rs` line 186; `Camera3d` at line 273 | Its shapes, made in code, and its camera |
| [`aim`](aim/assist.md#the-aim-example) | `Mesh3d` at `examples/aim/src/lib.rs` line 217; `Camera3d` at line 243 | Boxes for the yard and the targets; a camera with a 55 degree view from 0.3 to 80 metres |
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `Mesh3d` at `examples/aim-targets/src/lib.rs` line 355; `Camera3d` at line 184 | Changes the `Mesh3d` of the Blender object that is being helped towards, so that it lights up |
| [`assets`](assets.md#the-assets-example) | `Mesh3d` at `examples/assets/src/lib.rs` line 83; `Camera3d` at line 70 | Draws a tree loaded from an OBJ file five times, textured |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Mesh3d` at `examples/auto-lod/src/lib.rs` line 118; `Camera3d` at line 109 | An unlit ground under the model; a camera that sets only `near` and `far` |
| [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) | `Mesh3d` at `examples/bigvram/src/lib.rs` line 147; `Camera3d` at line 142 | One ball wrapped in a large texture, to show that 3D can draw from it |
| [`blast`](blast/example.md#the-blast-example) | `Mesh3d` at `examples/blast/src/lib.rs` line 276; `Camera3d` at line 352 | Its shapes, made in code, and its camera |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Mesh3d` at `examples/bumps/src/lib.rs` line 312; `Camera3d` at line 386 | Boxes for the level, and a ramp made with `Mesh::new` |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Mesh3d` at `examples/cameras/src/lib.rs` line 209; `Camera3d` at line 241 | Boxes for the level; one lens (`Camera3d`) shared by its four cameras |
| [`city`](city.md#the-city-example) | `Mesh3d` at `examples/city/src/lib.rs` line 384; `Camera3d` at line 209 | Its counts of what is drawn, and its camera |
| [`climb`](climbing/climb.md#the-climb-example) | `Mesh3d` at `examples/climb/src/lib.rs` line 203; `Camera3d` at line 245 | Boxes for the wall and the shelf |
| [`cubes`](#the-cubes-example) | `Mesh3d` at `examples/cubes/src/lib.rs` line 60; `Camera3d` at line 55; `Light` at line 39 | The whole example: seven boxes, a default camera, a light along the view |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `Mesh3d` at `examples/debugs/src/lib.rs` line 138; `Camera3d` at line 163 | Boxes for the small level the debugging tools draw over |
| [`display`](display.md#the-display-example) | `Mesh3d` at `examples/display/src/lib.rs` line 107; `Camera3d` at line 103; `Light` at line 88 | A cube and a disc that must keep their shapes in PAL, NTSC and 16:9 |
| [`doors`](levels/flow.md#the-doors-example) | `Mesh3d` at `examples/doors/src/lib.rs` line 206; `Camera3d` at line 222 | Its shapes, made in code, and its camera |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `Mesh3d` at `examples/draw-distance/src/lib.rs` line 245; `Camera3d` at line 229 | Its shapes, made in code, and its camera |
| [`dusk`](lighting/examples.md#the-dusk-example) | `Mesh3d` at `examples/dusk/src/lib.rs` line 124; `Camera3d` at line 188 | A smooth white ball under coloured lights; reads the level's camera from Blender |
| [`embers`](particles/examples.md#the-embers-example) | `Mesh3d` at `examples/embers/src/lib.rs` line 202; `Camera3d` at line 227 | An unlit wall and a pane of glass for the particles to be seen against |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Mesh3d` at `examples/extras/src/lib.rs` line 109; `Camera3d` at line 215 | Keeps the crate's `Mesh3d` from Blender to make copies of; a camera that goes round the scene |
| [`feet`](ik.md#the-feet-example) | `Mesh3d` at `examples/feet/src/lib.rs` line 169; `Camera3d` at line 226 | Boxes for the stairs and the slope |
| [`fields`](tiles/examples.md#the-fields-example) | `Mesh3d` at `examples/fields/src/lib.rs` line 153; `Camera3d` at line 158 | Its shapes, made in code, and its camera |
| [`fog`](effects/fog.md#the-fog-example) | `Mesh3d` at `examples/fog/src/lib.rs` line 115; `Camera3d` at line 95 | A long ground and blocks out to 99.5 metres; a camera whose `far` is the fog's end |
| [`gallery`](examples/gallery.md) | `Mesh3d` at `examples/gallery/src/lib.rs` line 253 | Reads the `Mesh3d`s of props from Blender to check their materials |
| [`gleamway`](examples/gleamway.md) | `Mesh3d` at `examples/gleamway/src/world.rs` line 423; `Camera3d` at line 370 | Textured walls made in code, as children of the level's root |
| [`grabs`](climbing.md#the-grabs-example) | `Mesh3d` at `examples/grabs/src/lib.rs` line 188; `Camera3d` at line 217 | One cube stretched into a thin bar along every edge that can be grabbed |
| [`guards`](sight/guards.md#the-guards-example) | `Mesh3d` at `examples/guards/src/lib.rs` line 130; `Camera3d` at line 515 | Its shapes, made in code, and its camera |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `Mesh3d` at `examples/hitboxes/src/lib.rs` line 162; `Camera3d` at line 235 | Its shapes, made in code, and its camera |
| [`hopper`](examples/hopper.md) | `Camera3d` at `examples/hopper/src/lib.rs` line 241 | A follow camera with a 55 degree view; the meshes come from Blender |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Mesh3d` at `examples/lantern/src/lib.rs` line 197; `Camera3d` at line 312 | Unlit boxes with a colour per face, as baked light |
| [`layers`](animation/layers.md#the-layers-example) | `Mesh3d` at `examples/layers/src/lib.rs` line 131; `Camera3d` at line 152 | A ground for the animated figure to stand on |
| [`ledges`](climbing.md#the-ledges-example) | `Mesh3d` at `examples/ledges/src/lib.rs` line 213; `Camera3d` at line 253 | Boxes for the row of blocks and the fence |
| [`levels`](levels/example.md#the-levels-example) | `Mesh3d` at `examples/levels/src/lib.rs` line 240 | A `Mesh3d` kept on purpose after its mesh and texture were unloaded: the ids are stale and it is not drawn |
| [`lod`](lod/examples.md#the-lod-example) | `Mesh3d` at `examples/lod/src/lib.rs` line 114; `Camera3d` at line 132 | Its shapes, made in code, and its camera |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Mesh3d` at `examples/lod-props/src/lib.rs` line 232; `Camera3d` at line 223 | An unlit ground under four urns |
| [`mist`](effects/fog.md#the-mist-example) | `Mesh3d` at `examples/mist/src/lib.rs` line 143; `Camera3d` at line 124 | A ground of many strips made with `Mesh::new`, posts, a textured pond |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | `Mesh3d` at `examples/mixes/src/lib.rs` line 110; `Camera3d` at line 215 | Unlit tiles that are added to and taken away from a wall |
| [`models`](models/materials.md#the-models-example) | `Mesh3d` at `examples/models/src/lib.rs` line 91; `Camera3d` at line 86; `Light` at line 33 | Three balls (flat, smooth, textured) and a signpost merged from three boxes |
| [`motor`](characters/intent.md#the-motor-example) | `Mesh3d` at `examples/motor/src/lib.rs` line 276; `Camera3d` at line 341 | Characters built from two boxes each, as children of the entity that moves |
| [`moves`](characters/moves.md#the-moves-example) | `Mesh3d` at `examples/moves/src/lib.rs` line 308; `Camera3d` at line 424; `Light` at line 184 | Its shapes, made in code, and its camera |
| [`occluders`](occluders.md#the-occluders-example) | `Mesh3d` at `examples/occluders/src/lib.rs` line 361; `Camera3d` at line 339 | Its shapes, made in code, and its camera |
| [`playground`](blender/playground.md#the-playground-example) | `Mesh3d` at `examples/playground/src/lib.rs` line 473; `Camera3d` at line 591 | The guard's colour tells the checks when he blinks; the camera of the level is looked up by its component |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Mesh3d` at `examples/projectiles/src/lib.rs` line 203; `Camera3d` at line 252 | Its shapes, made in code, and its camera |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `Mesh3d` at `examples/ragdoll/src/lib.rs` line 377; `Camera3d` at line 430 | Its shapes, made in code, and its camera |
| [`rally`](examples/rally.md) | `Mesh3d` at `examples/rally/src/lib.rs` line 407; `Camera3d` at line 211; `Light` at line 101 | Repaints each car's body from Blender; a brighter light (`ambient` 0.45) and `far` 150 |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Mesh3d` at `examples/reactions/src/lib.rs` line 248; `Camera3d` at line 444 | Its shapes, made in code, and its camera |
| [`rope`](rope.md#the-rope-example) | `Mesh3d` at `examples/rope/src/lib.rs` line 214; `Camera3d` at line 264 | Its shapes, made in code, and its camera |
| [`scene`](examples/scene.md) | `Mesh3d` at `examples/scene/src/lib.rs` line 250; `Camera3d` at line 106 | Asks which Blender objects have a `Mesh3d`; finds the level's own camera |
| [`states`](animation/states.md#the-states-example) | `Mesh3d` at `examples/states/src/lib.rs` line 341; `Camera3d` at line 450 | The floor, and its camera |
| [`streaming`](tiles/examples.md#the-streaming-example) | `Mesh3d` at `examples/streaming/src/lib.rs` line 120; `Camera3d` at line 125 | Its shapes, made in code, and its camera |
| [`stress`](measuring/time-and-memory.md#the-stress-example) | `Mesh3d` at `examples/stress/src/lib.rs` line 202; `Camera3d` at line 108 | Grids of turning boxes or smooth balls, to time a frame |
| [`surfaces`](effects.md#the-surfaces-example) | `Mesh3d` at `examples/surfaces/src/lib.rs` line 203; `Camera3d` at line 157 | Reads the `Mesh3d`s of a level from Blender to check their materials |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `Mesh3d` at `examples/sweeps/src/lib.rs` line 206; `Camera3d` at line 231 | Boxes for the small level the ball bounces in |
| [`targets`](aim.md#the-targets-example) | `Mesh3d` at `examples/targets/src/lib.rs` line 242; `Camera3d` at line 300 | Boxes for the walls and the crates that are shot at |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Mesh3d` at `examples/thicket/src/kinds/gardener.rs` line 189; `Camera3d` at `examples/thicket/src/lib.rs` line 157 | A thrown jar is a small ball made in code; the camera looks down on the garden |
| [`tweens`](time/tweens.md#the-tweens-example) | `Mesh3d` at `examples/tweens/src/lib.rs` line 290; `Camera3d` at line 285 | One red cube that a tween turns there and back |
| [`walker`](characters.md#the-walker-example) | `Mesh3d` at `examples/walker/src/lib.rs` line 256; `Camera3d` at line 299 | Boxes for the level; a body and a head as children of the character |
| [`workflow`](workflow/example.md#the-workflow-example) | `Mesh3d` at `examples/workflow/src/lib.rs` line 343; `Camera3d` at line 216 | Its checks count the meshes; its camera |

### What it costs

Console status: **run on a real PlayStation 2**.

- The work on each corner runs on the vector unit, at 70 cycles a triangle. `models`
  (900 lit triangles) takes 2.5 ms a frame on a console.
- Each mesh has a fixed cost: 16 quadwords (a quadword is 16 bytes) for every batch of
  up to 110 triangles. So 100 small meshes cost more than one mesh with the same
  triangles: join scenery that never moves and is seen together (`Mesh::merged`,
  [`Mesh::repeated`](models/billboards-and-copies.md#many-copies-of-one-mesh)).
- A mesh out of view is skipped before any per-triangle work: only a ball around it is
  tested.
- A mesh that reaches the near distance, or the edge of what the graphics chip can draw
  (1023 pixels around the screen's centre), is also looked through on the main CPU, which
  cuts and draws the triangles that cross the edge. What counts is how many do, not how
  large the mesh is.
- A mesh laid out for the vector unit takes 144 bytes a triangle, once per shading
  style (flat, smooth), the first time it is drawn that way.

More on what 3D costs and how to measure it: [Performance: 3D](performance.md#3d).

### The `cubes` example

#### What it shows

The first 3D program: lit cubes, a camera and a depth buffer, with text on top. A red
cube stands in front of a larger blue one that is drawn after it; the checks make sure
the blue one does not cover it. After the checks the small cubes start to spin.

![A red cube in front of a larger blue one, four small yellow cubes turned differently around them, and white text below](images/examples/cubes.png)
*`cubes`: every yellow cube is the same mesh as the red one, at half size and turned;
their faces are brighter the more squarely they face the light.*

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc cubes --run` |
| In a browser | `./x web cubes --run` |
| On a console | `./x ps2 cubes --release --run` |
| Its checks | `./x pc cubes --test`, `./x web cubes --test`, `./x ps2 cubes --release --test` |

#### Controls

None: it runs by itself. The program reads no button and no stick, so neither the
controller nor the keys that stand in for it on a PC (W A S D, the mouse, Space and the
rest of [the fixed layout](input.md#keyboard-and-mouse)) do anything. Nothing moves for
the first 20 frames; then the four small cubes spin for as long as it runs.

#### Its assets

None: everything is made in code. The seven boxes are two `Mesh::cube`s and one
`Mesh::cuboid`; the text uses the engine's built-in font. To change any of it, change
`setup`.

#### A tour of the source

Everything is in `examples/cubes/src/lib.rs` (166 lines); `src/main.rs` only calls it,
so that the same program is a window on a PC, a page in a browser and a disc for the
console.

**1. The `App`** is quoted [above](#the-smallest-3d-program). Three systems are
registered: `setup` in `Startup` (once), `spin` in `Update` (every frame), and `checks`
in `First` (at the very start of every frame, so that it looks at the picture the frame
before has just shown).

**2. `setup`** makes three meshes and spawns the camera, the seven boxes (both quoted
above) and one line of text:

From `examples/cubes/src/lib.rs`, lines 84-87:

```rust
    commands.spawn((
        Text::new("3D ON THE PS2", 3, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -215.0, 0.0),
    ));
```

[Text](2d/text.md#text) is 2D: its `Transform` is in pixels from the middle of the screen
with y up, so −215 is near the bottom. Everything 2D is drawn after the 3D picture,
over it, with no camera of its own. That is how a game shows a score over its world.

**3. `spin`** (quoted above) does nothing until the checks have run, so that the
picture they read is the same on every machine, then turns the small cubes.

**4. `checks`** runs once, at frame 20. It first reads counters the engine keeps
([Frame counters](debugging/counters-and-example.md#frame-counters)):

From `examples/cubes/src/lib.rs`, lines 113-118:

```rust
    t.check(
        "every box goes to the vector unit; the CPU adds only what crosses the edge",
        stats.triangles >= 7 * 12 && stats.triangles < 7 * 12 + 12,
    );
    t.check("a depth buffer was set up", display.screen.has_depth());
    t.check("vertex work runs on the vector unit", display.uses_vu1());
```

Seven boxes of 12 triangles are 84, and all of them go to the vector unit. Where a
box reaches past the edge of what can be drawn, the main CPU cuts and draws the few
triangles that cross it as well, so the check allows up to 11 more. (On a PC the
program prints `84 triangles`.)

Then it takes a copy of the screen and reads single pixels from it. `at(x, y)` is a
pixel counted from the middle of the screen, and `near` allows two steps of colour,
because the console rounds its arithmetic slightly differently:

From `examples/cubes/src/lib.rs`, lines 130-138:

```rust
    // The red cube's front face is at the centre of the screen, fully lit: its own colour.
    t.check(
        "near cube: front face has its full colour",
        near(at(0, 0), RED),
    );
    t.check(
        "near cube hides the cube drawn after it",
        near(at(40, 30), RED) && near(at(-40, -30), RED),
    );
```

Last, it works out a checksum of the whole picture and compares it with the one a real
console gave:

From `examples/cubes/src/lib.rs`, lines 160-164:

```rust
    let crc = snap.crc32();
    println!("framebuffer crc32 = {crc:#010x}");
    if display.screen.height == 512 {
        t.check("picture is identical to the reference", crc == PAL_CRC32);
    }
```

`PAL_CRC32` is `0x97fc_3c44`. The PC and the web builds reproduce a PAL console's
picture bit for bit, so any change to what is drawn fails this check, however small.

#### What it checks

10 checks (`./x pc cubes --test`); the program prints each with `ok` or `FAIL`:

- every box goes to the vector unit; the CPU adds only what crosses the edge
- a depth buffer was set up
- vertex work runs on the vector unit
- near cube: front face has its full colour
- near cube hides the cube drawn after it
- far cube shows beside the near one
- background beyond the cubes
- near cube has the expected size
- text is drawn over the 3D scene
- picture is identical to the reference

What they prove:

- **The first three**: the fast path is in use. All 84 triangles went to the vector
  unit, a depth buffer exists, and the corners were not worked out on the main CPU.
- **"near cube: front face has its full colour"**: the light formula. A face turned
  straight to the light shows exactly the `Mesh3d`'s colour.
- **"near cube hides the cube drawn after it"** and **"far cube shows beside the near
  one"**: the depth buffer. The blue cube is drawn later and is still behind.
- **"background beyond the cubes"**: the `ClearColor` is where nothing is drawn.
- **"near cube has the expected size"**: the camera's field of view and distance. The
  red face ends between 50 and 70 pixels from the middle.
- **"text is drawn over the 3D scene"**: 2D comes after 3D.
- **"picture is identical to the reference"**: the whole picture is, bit for bit, what
  a real console drew.

#### Ideas to change

Edits to `examples/cubes/src/lib.rs`; `git checkout examples/cubes` puts it back. More
are under [Try changing](#try-changing).

| Change | What happens |
|---|---|
| The camera's `Camera3d::default(),` → `Camera3d { fov_degrees: 90.0, ..Camera3d::default() },` | A wider view: more of the world fits, so everything is smaller (first picture below). Run: 6 checks pass; "near cube hides the cube drawn after it", "far cube shows beside the near one", "near cube has the expected size" and "picture is identical to the reference" fail |
| `Mesh3d::new(cube, RED)` → `Mesh3d::new(cube, RED).smooth()` | The red cube is shaded smoothly: its front face is no longer one full red but darker, with a gradient across it (second picture below). Run: 6 checks pass; "near cube: front face has its full colour", "near cube hides the cube drawn after it", "near cube has the expected size" and "picture is identical to the reference" fail. See [Materials](models/materials.md#materials) |
| `Spin(axis.normalize(), 0.02 + 0.01 * i as f32)` → `0.2 + 0.1 * i as f32` | The small cubes spin ten times as fast. All 10 checks still pass: `spin` does nothing until frame 20, and the checks look at frame 20 |
| Delete the four lines that spawn the `Text` | No writing under the cubes. "text is drawn over the 3D scene" fails, because no pixel of that row is white any more, and so does "picture is identical to the reference"; 8 pass |

![The cubes seen with a field of view of 90 degrees: the same scene, about half as large, with more floor and background around it](images/models/cubes-fov-90.png)
*`fov_degrees: 90.0`: the camera has not moved, but it sees more.*

![The red cube smooth-shaded: its front face is a dark red with a lighter diagonal band](images/models/cubes-smooth.png)
*`.smooth()` on a cube: each corner is lit by the average of its three faces, so no
face gets its full colour. Smooth shading is for round things.*

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 85 |
| [Files on the development machine](assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 159 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 36 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 90 |
| [3D meshes, a camera and a light](#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 60; `Camera3d` at line 55; `Light` at line 39 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 104 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Light`](reference.md#light), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2. Its reference checksum, `0x97fc3c44`, is that
console's picture.

#### Files

`examples/cubes/src/lib.rs` is the whole program; `examples/cubes/src/main.rs` starts
it on a PC.

#### See also

- [`models`](models/materials.md#the-models-example): the next step: balls, smooth shading, a texture.
- [Performance: 3D](performance.md#3d): what meshes cost on a console.
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## The `Model` property

### What it does

Gives an object the look of a character or a prop: the file it names is loaded and spawned
under the object. An empty with `Model` = `CH_Guard` stands in the level as a guard with
his animations.

### Where to put it in Blender

On an **empty** where the model is to stand: Object Properties → Custom Properties → New,
type String.

### Value and default

| | |
|---|---|
| Value | Text: a collection's whole name, `CH_Walker` or `PROP_Lantern`. The prefix says which folder its file is in |
| Default | Not there: nothing is spawned |

### What it becomes in the game

A [`Model`](reference.md#model) on the object's entity, once the game has registered it
with `app.property::<Model>("Model")`. Adding the component spawns the scene under the
entity, which gets the scene's `AnimationPlayer`.

### The same from code

The guard of `examples/workflow` is made this way by its [kind](workflow/kinds.md):

From `examples/workflow/src/kinds/guard.rs`:

```rust
            Model::character("Guard"),
```

`Model::prop("Lantern")` is a prop, and `Model::collection("CH_Guard")` reads the whole
name as the property does.

### What the converter and the loader do

The converter writes the text as it is. When the object is spawned, the text becomes a
file's name:

From `crates/bevy_ps2/src/kinds.rs`:

```rust
        let folder = if name.starts_with("PROP_") {
            "props"
        } else if name.starts_with("CH_") {
            "characters"
        } else {
            return None;
        };
        Some(Model(format!("{folder}/{name}.scn")))
```

### Try changing

No example sets the property on an object. The rows were run on empties added to a copy
of `examples/scene` that registers `Model`.

| Change | What happens |
|---|---|
| A name without its prefix (`Guard`) | No component, and no line printed |
| A name whose file does not exist (`CH_Gaurd`) | The game prints `Model: could not load characters/CH_Gaurd.scn` and why; the entity stays, unseen |
| A number instead of text | No component |
| Two empties with the same name | Two copies; the file is loaded once |

### Common mistakes

- **The game stops for a moment when the first one appears**: the file is read then. Load
  it with the level (`Scenes::load`, or `Levels::with_prop` for a prop).
- **Used for a still prop**: [`PropSpawn`](levels/placing.md#the-propspawn-property) places
  copies of a prop and needs no line in the game.

### Used in

Every example in which `Model` or `"Model"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `Model` at `examples/city/src/kinds/pedestrian.rs` line 57 | The pedestrians, by code |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Model` at `examples/thicket/src/kinds/beetle.rs` line 92 | Each kind puts its own model on its object |
| [`workflow`](workflow/example.md#the-workflow-example) | `Model` at `examples/workflow/src/kinds/guard.rs` line 68 | The guards, by code |

### Limits and messages

- One line is printed for a file that cannot be loaded.
- Console status: `Model` in code has passed on a console, in `workflow` and `city` (27
  December 2026); the property has not run there.
- The exporter must have **Include → Custom Properties** on, or it does not arrive.

## Related chapters

- [From Blender to the PS2](BLENDER.md): making models and levels in Blender, and what
  carries over.
- [Levels of detail](lod.md): fewer triangles far away, with `Lod` or `_LOD1` names in
  Blender.
- [Animation](animation.md): playing and mixing animations, events at a frame, and
  attaching a thing to a bone (a sword in a hand).
- [Feet on the ground, hands on points](ik.md): legs and arms placed by inverse
  kinematics.
- [Light, shadows and sky](lighting.md): baked light, coloured suns, lamps, shadows.
- [Fog, glows and moving textures](effects.md): fog, textures that slide, and meshes
  added to or taken away from what is behind them.
- [Cameras](camera.md): cameras that follow, sit on rails, shake and glide.
- [Sprites, text and tile maps](2d.md): the 2D that is drawn over the 3D picture, and
  the sprite sheets billboards can show.
- [Performance](performance.md): what 3D costs on a console and how to measure it.
