# More for models

Billboards, level of detail, animation blending and events, attaching to bones, many
copies, feet on the ground. Each is a component of its own; add the ones you want. A
game that adds none of them has no code for them and pays nothing. `examples/extras`
uses the first six and is the place to copy from (feet on the ground have an example of
their own, `examples/feet`):

```sh
./x pc extras --run        # or: ./x web extras --run, ./x ps2 extras --run
```

**None of this has run on a console yet.** It passes its checks on a PC and in a
browser and compiles for the console; every cost below that is not marked as measured
is worked out, not measured.

| Want | Add | Cost on a console (worked out) |
|---|---|---|
| A picture that faces the camera: a far tree, a pickup, smoke | `Billboard` | one sprite each: five register writes, no vector-unit work |
| Fewer triangles far away | `Lod`, or `_LOD1` names in Blender | one distance per entity per frame; saves 70 cycles per triangle dropped |
| Walk that becomes run without a jump | `AnimationBlend` | both animations sampled while they are mixed, then one again |
| Aim with the arms whatever the legs do | `AnimationLayers` with a `BoneMask` | one more animation sampled a layer, mixed into the masked bones only |
| A footstep sound on the right frame | `AnimationEvents` | a comparison per event per frame |
| A sword in a hand | `BoneAttachment` | nothing after the first frame: it becomes a child of the bone |
| Hundreds of the same thing | `Instances`, or `Mesh::repeated` | see [step 6](#6-many-copies) |
| Feet that stand on steps and slopes | `FootIk` (or `two_bone_ik` on any two bones) | two floor lookups and two small solves per character per frame (no `acos`; a few hundred float operations) |

## 1. Billboards

A `Billboard` is a picture with a place in the world. Its size is in metres, it shrinks
with distance, and what stands in front of it hides it.

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let tree = display.load_image_asset("tree.qoi").unwrap();
    commands.spawn((
        // Two metres wide, three high, standing on its entity's place.
        Billboard::new(tree, Vec2::new(2.0, 3.0)).standing(),
        Transform::from_xyz(4.0, 0.0, -12.0),
    ));
}
```

- `Billboard::new` centres the picture on the entity and turns it to the camera fully:
  it looks the same from every side, as a spark or a pickup should.
- `.standing()` keeps it upright in the world with its bottom edge on the entity's
  place, as a tree should: seen from above it gets shorter instead of tipping back.
- The picture is cut out where the texture is less than half opaque (`cutout:
  Some(128)`), and such billboards hide each other correctly in any order. For smoke or
  a glow use `.soft()`: every pixel is mixed over what is behind it, and the soft ones
  are drawn last, from the farthest to the nearest.
- `.region((left, top, right, bottom))` shows part of a texture. With a
  [`SpriteAnimation`](reference.md#spriteanimation) on the same entity (and no
  `Sprite`), the billboard shows that animation's frames:

```rust
let sheet = SpriteSheet::grid(flame_texture, 16, 16, 4, 1);
commands.spawn((
    Billboard::new(sheet.texture, Vec2::splat(0.5)).soft(),
    SpriteAnimation::new(sheet, 0, 3, 0.1),
    Transform::from_xyz(0.0, 1.5, 0.0),
));
```

**How it is drawn, and why.** As one sprite of the graphics chip: the CPU works out
where the billboard's middle is on screen and how large a metre is there, and writes
five registers. The other way, two triangles through the mesh path, would mean eighteen
quadwords of corners rewritten every frame and the vector unit working out six corners
where one point is enough. A picture that faces the camera has one depth all over and
no perspective across it, which is exactly what a sprite is. Billboards with the same
texture that follow each other share their set-up.

What follows from that choice:

- A billboard stays upright on the screen when the camera rolls.
- Billboards are drawn after all the meshes, see-through meshes included: a billboard
  behind a window is drawn over the glass's tint, not under it.
- A billboard has one depth. Where a large one stands in sloping ground, the ground
  cuts it along a straight line.
- No light falls on billboards; use `tint`.

`FrameStats::billboards` counts the ones drawn.

## 6. Many copies

First, what copies cost today. A thousand entities with the same `Mesh3d` already share
the mesh's triangles; each copy that is in view costs a fixed hand-off to the vector
unit (sixteen quadwords of settings and three tags, however small the mesh), and each
is an entity: about 170 ns a frame for Bevy to keep (measured on a console), plus a
`Transform` passed down.

There are two ways to do better, for two cases.

**Scenery that never moves: one mesh.** `Mesh::repeated` makes one mesh of a copy at
each place. The triangles are laid out once and the fixed cost is paid per 110
triangles instead of per copy:

```rust
let places: Vec<Transform> = tuft_places();
let patch = meshes.get(tuft).unwrap().repeated(&places);
commands.spawn((Mesh3d::new(meshes.add(patch), Color(255, 255, 255)), Transform::default()));
```

It costs memory (144 bytes a triangle for every copy), and the copies are in view or
out of it together: make one such mesh per patch of ground, not one for the level.

**Copies that move, come and go: `Instances`.** One entity that holds the places of all
its copies, relative to its own `Transform`:

```rust
let crate_mesh = scenes.mesh_named(crates, "Crate").unwrap();  // or Mesh3d::new(..)
let mut field = Instances::new(crate_mesh, 200);               // room for 200, fixed
for n in 0..120 {
    field.push(Transform::from_xyz(n as f32 * 2.0, 0.0, 0.0));
}
commands.spawn((field, Transform::default()));
```

`push` answers `None` when it is full; `set(index, place)` moves a copy,
`swap_remove(index)` takes one out. Each copy is checked against the view on its own
and is drawn as any mesh is: same picture, same lighting. What it saves is the entity:
no `Transform` passed down per copy, no row in Bevy's tables, and the places in the
world are worked out only when something changed. What it does **not** save is the
hand-off to the vector unit, which stays one per copy in view: the vector-unit program
takes one matrix per batch, and it was not changed for this.

Measured on a PC (a release build; 500 copies of a 12-triangle crate, all in view, mean
of 50 frames; the scene around them is the same in all three):

| 500 crates as | Listing | Queueing for the vector unit | Meshes handed over | The frame's work |
|---|---|---|---|---|
| 500 entities | 6 µs | 417 µs | 593 | 13.2 ms |
| one `Instances` | 3 µs | 397 µs | 593 | 13.3 ms |
| one mesh (`Mesh::repeated`) | 0 µs | 105 µs | 94 | 12.6 ms |

Read it with care: a PC is not a console, most of the frame's work on a PC is the
software model of the graphics chip filling pixels, and the timings move by a few
percent from run to run. What it does show is where the cost is: in the per-copy
hand-off, which only the one mesh removes. **On a console none of the three has been
measured.** Expect `Instances` to save the entity's share (the 170 ns each, and the
transform pass) and the one mesh to save most of the queueing.

`FrameStats::instances` counts the copies handed to the renderer (before the view
check).

## The example

`examples/extras` shows all six in one scene, runs a nine-second script and then checks
what was on screen: the cards' pixels on the camera's way round, the rock's mesh at each
distance, the fish's events counted, the box on its fin. Its Blender file is
`examples/extras/art/Extras.blend`.

## The features of this chapter, one by one

### 3D meshes, a camera and a light

#### What it is

A `Mesh` is triangles in space; a `Mesh3d` draws one at its entity's place, seen through
a `Camera3d` and shaded by one white `Light`. Meshes are made in code (a box, a ball,
your own corners), read from an OBJ file, or come with a
[scene from Blender](BLENDER.md#scenes-from-blender).

#### Turn it on

Spawn a [`Camera3d`](reference.md#camera3d): that turns 3D on, and with it the depth
buffer. Add meshes to the [`Meshes`](reference.md#meshes) resource and spawn a
[`Mesh3d`](reference.md#mesh3d) for each thing to draw. The
[`Light`](reference.md#light) resource is there without asking.

#### Smallest example

```rust
fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = meshes.add(Mesh::cube(2.0));
    commands.spawn((Mesh3d::new(cube, Color(220, 60, 60)), Transform::default()));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Camera3d::fov_degrees` | 60 | Vertical field of view; the picture is 4:3 |
| `Camera3d::near`, `far` | 1, 100 | Nearest and farthest distance drawn. Keep `far / near` under about 200 |
| `Light::direction` | (−0.4, −1, −0.6) | The direction the white light travels in |
| `Light::ambient` | 0.3 | Brightness of surfaces the light does not reach: 0 black, 1 no shading |
| `Mesh::cube(size)`, `Mesh::cuboid(Vec3)`, `Mesh::sphere(radius, rings, segments)` | | Shapes made in code |
| `Mesh::new(positions, triangles)`, `Mesh::from_obj(text)`, `meshes.load_obj(name)` | | Your own corners, or an OBJ file |
| `Mesh::merged(&[(mesh, offset, color)])` | | Several meshes as one, each part in its own colour |
| `Mesh3d::new(mesh, color)` | flat shading | `.smooth()` shades across faces; `.textured(texture)` wraps a picture over it |

Conventions are Bevy's: +y up, a camera looks along its −z axis, a triangle faces you
when its corners run counter-clockwise. One unit is one metre in the examples.

#### Blender properties

None: this is set in code. A Blender level brings its own meshes, camera and sun: see
[Scenes from Blender](BLENDER.md#scenes-from-blender).

#### Example program

- [`cubes`](#the-cubes-example): lit cubes, a camera and a depth buffer, text on top.
- [`models`](#the-models-example): flat and smooth shading, a textured ball, a mesh
  merged from coloured parts.
- [`assets`](assets.md#the-assets-example): a model loaded from an OBJ file by name.

#### Used in

Every example in which `Mesh3d`, `Camera3d` or `Light` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Mesh3d` at `examples/aim/src/lib.rs` line 217; `Camera3d` at line 243 |  |
| [`aim-targets`](aim.md#the-aim-targets-example) | `Mesh3d` at `examples/aim-targets/src/lib.rs` line 355; `Camera3d` at line 184 |  |
| [`assets`](assets.md#the-assets-example) | `Mesh3d` at `examples/assets/src/lib.rs` line 83; `Camera3d` at line 70 |  |
| [`auto-lod`](lod.md#the-auto-lod-example) | `Mesh3d` at `examples/auto-lod/src/lib.rs` line 116; `Camera3d` at line 107 |  |
| [`bigvram`](measuring.md#the-bigvram-example) | `Mesh3d` at `examples/bigvram/src/lib.rs` line 147; `Camera3d` at line 142 |  |
| [`bumps`](collision.md#the-bumps-example) | `Mesh3d` at `examples/bumps/src/lib.rs` line 278; `Camera3d` at line 352 |  |
| [`cameras`](camera.md#the-cameras-example) | `Mesh3d` at `examples/cameras/src/lib.rs` line 196; `Camera3d` at line 228 |  |
| [`climb`](climbing.md#the-climb-example) | `Mesh3d` at `examples/climb/src/lib.rs` line 203; `Camera3d` at line 245 |  |
| [`cubes`](#the-cubes-example) | `Mesh3d` at `examples/cubes/src/lib.rs` line 60; `Camera3d` at line 55; `Light` at line 39 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Mesh3d` at `examples/debugs/src/lib.rs` line 138; `Camera3d` at line 163 |  |
| [`display`](display.md#the-display-example) | `Mesh3d` at `examples/display/src/lib.rs` line 107; `Camera3d` at line 103; `Light` at line 88 |  |
| [`dusk`](lighting.md#the-dusk-example) | `Mesh3d` at `examples/dusk/src/lib.rs` line 124; `Camera3d` at line 188 |  |
| [`embers`](particles.md#the-embers-example) | `Mesh3d` at `examples/embers/src/lib.rs` line 202; `Camera3d` at line 227 |  |
| [`extras`](#the-extras-example) | `Mesh3d` at `examples/extras/src/lib.rs` line 109; `Camera3d` at line 215 |  |
| [`feet`](ik.md#the-feet-example) | `Mesh3d` at `examples/feet/src/lib.rs` line 169; `Camera3d` at line 226 |  |
| [`fog`](effects.md#the-fog-example) | `Mesh3d` at `examples/fog/src/lib.rs` line 115; `Camera3d` at line 95 |  |
| [`gallery`](examples/gallery.md) | `Mesh3d` at `examples/gallery/src/lib.rs` line 253 |  |
| [`gleamway`](examples/gleamway.md) | `Mesh3d` at `examples/gleamway/src/world.rs` line 405; `Camera3d` at line 351 |  |
| `grabs` | `Mesh3d` at `examples/grabs/src/lib.rs` line 188; `Camera3d` at line 217 |  |
| [`hopper`](examples/hopper.md) | `Camera3d` at `examples/hopper/src/lib.rs` line 183 |  |
| [`lantern`](lighting.md#the-lantern-example) | `Mesh3d` at `examples/lantern/src/lib.rs` line 197; `Camera3d` at line 312 |  |
| [`layers`](animation.md#the-layers-example) | `Mesh3d` at `examples/layers/src/lib.rs` line 117; `Camera3d` at line 136 |  |
| [`ledges`](climbing.md#the-ledges-example) | `Mesh3d` at `examples/ledges/src/lib.rs` line 213; `Camera3d` at line 253 |  |
| [`levels`](levels.md#the-levels-example) | `Mesh3d` at `examples/levels/src/lib.rs` line 230 |  |
| `lod-props` | `Mesh3d` at `examples/lod-props/src/lib.rs` line 232; `Camera3d` at line 223 |  |
| [`mist`](effects.md#the-mist-example) | `Mesh3d` at `examples/mist/src/lib.rs` line 143; `Camera3d` at line 124 |  |
| [`mixes`](effects.md#the-mixes-example) | `Mesh3d` at `examples/mixes/src/lib.rs` line 110; `Camera3d` at line 215 |  |
| [`models`](#the-models-example) | `Mesh3d` at `examples/models/src/lib.rs` line 91; `Camera3d` at line 86; `Light` at line 33 |  |
| [`motor`](characters.md#the-motor-example) | `Mesh3d` at `examples/motor/src/lib.rs` line 276; `Camera3d` at line 341 |  |
| [`rally`](examples/rally.md) | `Mesh3d` at `examples/rally/src/lib.rs` line 407; `Camera3d` at line 211; `Light` at line 101 |  |
| [`scene`](examples/scene.md) | `Mesh3d` at `examples/scene/src/lib.rs` line 250; `Camera3d` at line 106 |  |
| [`stress`](measuring.md#the-stress-example) | `Mesh3d` at `examples/stress/src/lib.rs` line 202; `Camera3d` at line 108 |  |
| `surfaces` | `Mesh3d` at `examples/surfaces/src/lib.rs` line 203; `Camera3d` at line 157 |  |
| [`sweeps`](collision.md#the-sweeps-example) | `Mesh3d` at `examples/sweeps/src/lib.rs` line 206; `Camera3d` at line 231 |  |
| [`targets`](aim.md#the-targets-example) | `Mesh3d` at `examples/targets/src/lib.rs` line 242; `Camera3d` at line 300 |  |
| [`tweens`](time.md#the-tweens-example) | `Mesh3d` at `examples/tweens/src/lib.rs` line 290; `Camera3d` at line 285 |  |
| [`walker`](characters.md#the-walker-example) | `Mesh3d` at `examples/walker/src/lib.rs` line 250; `Camera3d` at line 293 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**. Vertex work runs on the vector unit
  at 70 cycles a triangle; `models` (900 lit triangles) takes 2.5 ms a frame there.
- Each mesh has a fixed cost (16 quadwords per batch of up to 110 triangles), so 100
  small meshes cost more than one mesh with the same triangles. A mesh out of view is
  skipped before any per-triangle work.
- A mesh that reaches the near distance or the edge of what the graphics chip can draw
  is also gone through on the main CPU: cut a large ground into tiles of 10 to 20 metres.

#### Guide and reference

- Guide: [Performance: 3D](performance.md#3d),
  [Reference: 3D](reference.md#3d)
- Reference: [`Camera3d`](reference.md#camera3d), [`Light`](reference.md#light),
  [`Mesh`](reference.md#mesh), [`Meshes`](reference.md#meshes),
  [`Mesh3d`](reference.md#mesh3d), [`ObjError`](reference.md#objerror)
- Related features: [Materials](#materials),
  [Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves),
  [Many copies of one mesh](#many-copies-of-one-mesh)

### Materials

#### What it is

How a mesh looks is set by the fields of its `Mesh3d`: a colour, a texture that repeats
or stops at its edge, smooth or flat shading, cut-out or see-through alpha, both sides
drawn, colours per corner, or no lighting at all. There is no separate material type. A
material made in Blender arrives as these same fields.

#### Turn it on

Set the fields of a [`Mesh3d`](reference.md#mesh3d) in code, or set up the material
in Blender and export the scene. Nothing is switched on.

#### Smallest example

```rust
// A pane of glass: see-through, seen from both sides.
let mut pane = Mesh3d::new(quad, Color(170, 220, 255));
pane.alpha_mode = AlphaMode::Blend;
pane.opacity = 110;
pane.double_sided = true;
commands.spawn((pane, Transform::from_xyz(0.0, 1.0, 0.0)));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `color` | | Multiplied with the texture and the mesh's face or corner colours; white leaves them unchanged |
| `texture` | `None` | A picture wrapped over the mesh, which needs texture coordinates |
| `smooth` | `false` | Shade smoothly across faces instead of each face flat |
| `alpha_mode` | `Opaque` | [`AlphaMode`](reference.md#alphamode): `Opaque`, `Cutout(u8)` (leaves, fences) or `Blend` (glass, water) |
| `opacity` | 255 | How solid the mesh is, with `AlphaMode::Blend` or a [`Blend`](reference.md#blend) beside it |
| `repeat` | `true` | Texture coordinates outside 0..1 tile the texture, or stop at its edge |
| `double_sided` | `false` | Draw triangles seen from behind too |
| `unlit` | `false` | Ignore every light and show the colours exactly as they are: [baked light](lighting.md#baked-light) |
| `Mesh::with_corner_colors`, `with_face_colors` | | Vertex painting: a colour per corner or per triangle |

#### Blender properties

Materials themselves are set up with Blender's shader nodes, not with properties. Three
object properties change how a mesh is drawn:

- [`Blend`](effects.md#the-blend-property): added to, or taken away from, what is behind it.
- [`ScrollU`](effects.md#the-scrollu-property), [`ScrollV`](effects.md#the-scrollv-property): the
  texture slides.
- [`NoFog`](effects.md#the-nofog-property): the fog leaves it alone.

#### Example program

- [`gallery`](examples/gallery.md): five Blender props: vertex colours, a texture,
  several materials on one mesh, see-through glass, a cut-out seen from both sides.
- [`scene`](examples/scene.md): a repeating texture, a cut-out fence, a see-through
  pond and vertex colours in one level.
- [`models`](#the-models-example): smooth shading and a texture, set in code.

#### Used in

Every example in which `AlphaMode`, `.textured`, `.double_sided` or `.unlit` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`assets`](assets.md#the-assets-example) | `.textured` at `examples/assets/src/lib.rs` line 83 |  |
| [`bigvram`](measuring.md#the-bigvram-example) | `.textured` at `examples/bigvram/src/lib.rs` line 149 |  |
| [`bumps`](collision.md#the-bumps-example) | `.double_sided` at `examples/bumps/src/lib.rs` line 285 |  |
| [`cameras`](camera.md#the-cameras-example) | `.unlit` at `examples/cameras/src/lib.rs` line 207 |  |
| [`embers`](particles.md#the-embers-example) | `AlphaMode` at `examples/embers/src/lib.rs` line 238; `.unlit` at line 204 |  |
| [`fog`](effects.md#the-fog-example) | `.unlit` at `examples/fog/src/lib.rs` line 116 |  |
| [`gallery`](examples/gallery.md) | `AlphaMode` at `examples/gallery/src/lib.rs` line 262; `.double_sided` at line 265 |  |
| [`gleamway`](examples/gleamway.md) | `.textured` at `examples/gleamway/src/world.rs` line 405 |  |
| [`lantern`](lighting.md#the-lantern-example) | `.unlit` at `examples/lantern/src/lib.rs` line 198 |  |
| [`levels`](levels.md#the-levels-example) | `.textured` at `examples/levels/src/lib.rs` line 230 |  |
| [`mist`](effects.md#the-mist-example) | `.textured` at `examples/mist/src/lib.rs` line 193; `.unlit` at line 144 |  |
| [`mixes`](effects.md#the-mixes-example) | `AlphaMode` at `examples/mixes/src/lib.rs` line 246; `.textured` at line 241; `.unlit` at line 112 |  |
| [`models`](#the-models-example) | `.textured` at `examples/models/src/lib.rs` line 103 |  |
| `surfaces` | `.unlit` at `examples/surfaces/src/lib.rs` line 452 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2** (cut-out and see-through alpha,
  repeating textures, double-sided, unlit, vertex colours).
- See-through meshes are sorted and drawn last, farthest first: keep them few and small
  on screen. Cut-outs cost almost nothing extra.
- A texture has sides that are powers of two; the converter resizes others, to at most
  256 a side by default, and reduces them to 256 colours.
- Roughness, metal and normal maps are not carried over: the console lights each corner
  of a triangle once. Textures on meshes are not smoothed.
- Several materials on one Blender mesh become one `Mesh3d` each.

#### Guide and reference

- Guide: [From Blender to the PS2: Materials](BLENDER.md#materials),
  [What carries over](BLENDER.md#what-carries-over)
- Reference: [`Mesh3d`](reference.md#mesh3d),
  [`AlphaMode`](reference.md#alphamode), [`Mesh`](reference.md#mesh)
- Related features: [3D meshes, a camera and a light](#3d-meshes-a-camera-and-a-light),
  [Baked light](lighting.md#baked-light), [Blend modes: glow and shade](effects.md#blend-modes-glow-and-shade),
  [Textures that move](effects.md#textures-that-move)

### Billboards

#### What it is

A `Billboard` is a picture with a place in the 3D world that always faces the camera: a
far tree, a pickup, a puff of smoke. Its size is in metres, it shrinks with distance,
and what stands in front of it hides it.

#### Turn it on

Spawn a [`Billboard`](reference.md#billboard) with a `Transform`. Its work is a job
enlisted when the first `Billboard` appears: a game without one has no code for it.

#### Smallest example

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let tree = display.load_image_asset("tree.qoi").unwrap();
    commands.spawn((
        // Two metres wide, three high, standing on its entity's place.
        Billboard::new(tree, Vec2::new(2.0, 3.0)).standing(),
        Transform::from_xyz(4.0, 0.0, -12.0),
    ));
}
```

#### Settings and defaults

| Setting | Default (`Billboard::new(texture, size)`) | What it is |
|---|---|---|
| `texture`, `size` | | The picture, and its width and height in metres (times the entity's scale) |
| `region` (`.region((left, top, right, bottom))`) | `None` | Only this part of the texture, in texels |
| `tint`, `opacity` | white, 255 | Multiplies the texture's colour; how opaque it is |
| `offset` | (0, 0) | Where the picture is relative to the entity, in widths and heights: (0, 0.5) stands on it |
| `upright` | `false` | Turn only about the vertical axis, or face the camera fully |
| `cutout` | `Some(128)` | Pixels with alpha below this are left out. `None`: soft, mixed over what is behind |
| `.standing()` | | Sets `upright` and stands the picture on the entity's place: a tree |
| `.soft()` | | Sets `cutout` to `None`: smoke, a glow |

With a [`SpriteAnimation`](reference.md#spriteanimation) on the same entity and no
`Sprite`, the billboard shows that animation's frames.

#### Blender properties

None: this is set in code. To place billboards from a level, spawn them at
[markers](BLENDER.md#marker-names-name-name001-name002).

#### Example program

- [`extras`](#the-extras-example): three upright cards, one that faces the camera
  fully, one hidden inside a box, a soft see-through one, and one that shows a
  `SpriteAnimation`.

#### Used in

Every example in which `Billboard` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](#the-extras-example) | `Billboard` at `examples/extras/src/lib.rs` line 241 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and in a browser.
- One sprite of the graphics chip each: five register writes and no vector-unit work
  (worked out, not measured). `FrameStats::billboards` counts the ones drawn.
- Billboards are drawn after all the meshes, see-through ones included: a billboard
  behind a window is drawn over the glass's tint.
- A billboard has one depth all over: sloping ground cuts a large one along a straight
  line. It stays upright on the screen when the camera rolls.
- No light falls on billboards: use `tint`.

#### Guide and reference

- Guide: [More for models: 1. Billboards](#1-billboards)
- Reference: [`Billboard`](reference.md#billboard),
  [`FrameStats`](reference.md#framestats)
- Related features: [Sprite sheets and animation](2d.md#sprite-sheets-and-animation),
  [Particles](particles.md#particles-2), [Level of detail by distance](lod.md#level-of-detail-by-distance-1)

### Many copies of one mesh

#### What it is

Two ways to draw hundreds of the same thing for less than hundreds of entities.
`Instances` is one entity that holds the places of all its copies, for copies that move,
come and go. `Mesh::repeated` makes one mesh out of a copy at each place, for scenery
that never moves.

#### Turn it on

Spawn an [`Instances`](reference.md#instances) component with a `Transform`; its work
is a job enlisted when the first one appears, so it costs nothing unless used. Or call
`mesh.repeated(&places)` on a [`Mesh`](reference.md#mesh) and draw the result with an
ordinary `Mesh3d`.

#### Smallest example

```rust
let mut posts = Instances::new(Mesh3d::new(post, Color(120, 90, 60)), 64);   // room for 64
for n in 0..40 {
    posts.push(Transform::from_xyz(n as f32 * 1.5, 0.0, 0.0));
}
commands.spawn((posts, Transform::default()));

// Scenery that never moves: one mesh with a copy at each place.
let patch = meshes.get(tuft).unwrap().repeated(&places);
let patch = meshes.add(patch);
commands.spawn((Mesh3d::new(patch, Color(255, 255, 255)), Transform::default()));
```

#### Settings and defaults

| Setting | What it is |
|---|---|
| `Instances::new(mesh: Mesh3d, capacity)` | Room for `capacity` copies; it never grows |
| `Instances::at(mesh, &[Transform])` | Exactly these copies |
| `push(place)` | One more copy: its number, or `None` when full |
| `set(index, place)`, `swap_remove(index)`, `clear()` | Moves a copy; takes one out (the last one takes its number); takes all out |
| `places()`, `len()`, `capacity()` | What it holds |
| `scenes.mesh_named(scene, name)` | The `Mesh3d` of a Blender object, to make copies of |
| `mesh.repeated(&[Transform])` | A new `Mesh` with a copy of this one at each place |

Each copy's place is relative to the entity's `Transform`.

#### Blender properties

None: this is set in code. The places can come from a level's
[markers](BLENDER.md#marker-names-name-name001-name002).

#### Example program

- [`extras`](#the-extras-example): a field of 120 crates that is one entity.

#### Used in

Every example in which `Instances` or `.repeated` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](#the-extras-example) | `Instances` at `examples/extras/src/lib.rs` line 228; `.repeated` at line 493 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. None of the three ways
  (entities, `Instances`, one mesh) has been measured on a console.
- `Instances` saves the entities (about 170 ns a frame each on a console, and a
  `Transform` passed down). It does **not** save the hand-off to the vector unit, which
  stays one per copy in view.
- `Mesh::repeated` pays the fixed cost per 110 triangles instead of per copy. It costs
  memory (144 bytes a triangle for every copy), and its copies are in view or out of it
  together: make one per patch of ground, not one for the level.
- On a PC, 500 crates took 417 µs to queue as entities, 397 µs as one `Instances` and
  105 µs as one mesh. A PC is not a console: read it for where the cost is.
- `Instances` does not combine with a `Lod` or a `Skin`.

#### Guide and reference

- Guide: [More for models: 6. Many copies](#6-many-copies)
- Reference: [`Instances`](reference.md#instances), [`Mesh`](reference.md#mesh),
  [`Scenes`](reference.md#scenes), [`FrameStats`](reference.md#framestats)
- Related features: [3D meshes, a camera and a light](#3d-meshes-a-camera-and-a-light),
  [Level of detail by distance](lod.md#level-of-detail-by-distance-1), [Billboards](#billboards)

### Hiding an entity and all under it

#### What it is

`Hidden` on an entity leaves its meshes out of the picture, and those of its children,
their children and so on, until the component is removed. The entities go on moving,
animating and colliding. It is for a player the camera has come too close to, a thing
that blinks, or a model kept for later.

#### Turn it on

Insert the [`Hidden`](reference.md#hidden) component; remove it to show the entity
again. Its work is a job enlisted the first time it is used: a game that never uses it
has none of its code.

#### Smallest example

```rust
use bevy_ps2::Hidden;

commands.entity(player).insert(Hidden);
// ... and to show it again:
commands.entity(player).remove::<Hidden>();
```

Hiding the player when the camera is inside its head, from the camera guide:

```rust
let near = eye.translation.distance(at.translation + Vec3::Y * 0.9) < 0.8;
if near && !hidden {
    commands.entity(player).insert(Hidden);
} else if !near && hidden {
    commands.entity(player).remove::<Hidden>();
}
```

#### Settings and defaults

`Hidden` has no fields: it is there or it is not.

| Setting | What it is |
|---|---|
| `Hidden` on an entity | Its [`Mesh3d`](reference.md#mesh3d) and every `Mesh3d` under it are not drawn |
| `Has<Hidden>` in a query | Whether an entity is hidden now |

#### Blender properties

None: this is set in code.

#### Example program

- [`walker`](characters.md#the-walker-example): the character and everything under it are hidden
  when a wall brings the camera into its head; a box that starts hidden shows that what
  is under a hidden entity is left out too.

#### Used in

Every example in which `Hidden` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`walker`](characters.md#the-walker-example) | `Hidden` at `examples/walker/src/lib.rs` line 307 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. `walker` checks it on a
  PC and on the web.
- It hides meshes. A [`BlobShadow`](reference.md#blobshadow) on a hidden entity
  stays.
- Nothing else stops: a hidden entity goes on moving, animating and colliding.

#### Guide and reference

- Guide: [Cameras: 2. Keeping it out of walls](camera.md#2-keeping-it-out-of-walls)
- Reference: [`Hidden`](reference.md#hidden), [`Mesh3d`](reference.md#mesh3d)
- Related features: [A camera that follows](camera.md#a-camera-that-follows),
  [A first-person camera](camera.md#a-first-person-camera), [Blob shadows](lighting.md#blob-shadows)

## The examples of this chapter

### The `cubes` example

#### What it shows

3D: lit cubes, a camera and a depth buffer, with text on top. A red cube stands in front
of a larger blue one that is drawn after it; the checks make sure the blue one does not
cover it.

#### Picture

![The example cubes on screen](images/examples/cubes.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc cubes --run` |
| In a browser | `./x web cubes --run` |
| On a console | `./x ps2 cubes --release --run` |
| Its checks | `./x pc cubes --test`, `./x web cubes --test`, `./x ps2 cubes --release --test` |

#### Controls

None: it runs by itself.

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 85 |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 159 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 36 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 90 |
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

Passed on a real PlayStation 2.

#### Files

`examples/cubes/src/lib.rs`.

#### See also

- Guide: [Performance: 3D](performance.md#3d)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `extras` example

#### What it shows

More for models: a field of crates that is one entity, pictures that face the camera, a
rock that changes to coarser meshes at 12 and 24 metres, a fish that mixes and cross-fades
its animations with its tail's beats counted, and a box riding on its fin.

#### Picture

![The example extras on screen](images/examples/extras.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc extras --run` |
| In a browser | `./x web extras --run` |
| On a console | `./x ps2 extras --release --run` |
| Its checks | `./x pc extras --test`, `./x web extras --test`, `./x ps2 extras --release --test` |

#### Controls

None: it runs by itself: a script of nine seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](2d.md#sprites) | `TextureId` at `src/lib.rs` line 197 |
| [Sprite sheets and animation](2d.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 272; `SpriteAnimation` at line 275 |
| [Tile maps](2d.md#tile-maps) | `SpriteSheet` at `src/lib.rs` line 272 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 210; `SceneId` at line 108 |
| [`PROP_<Name>` collections](BLENDER.md#prop_name-collections) | the file `assets/props/PROP_Crate.glb` |
| [`CH_<Name>` collections](BLENDER.md#ch_name-collections) | the file `assets/characters/CH_Lumen.glb` |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 334; `.animation` at line 295 |
| [Bones and skins](animation.md#bones-and-skins) | `Skin` at `src/lib.rs` line 427 |
| [Mixing and cross-fading animations](animation.md#mixing-and-cross-fading-animations) | `AnimationBlend` at `src/lib.rs` line 300 |
| [Animation events](animation.md#animation-events-1) | `AnimationEvents` at `src/lib.rs` line 301; `AnimationEvent` at line 440 |
| [Things attached to bones](animation.md#things-attached-to-bones) | `BoneAttachment` at `src/lib.rs` line 310 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 295 |
| [Bone names](animation.md#bone-names) | `BoneAttachment` at `src/lib.rs` line 310 |
| [The `Event.<animation>.<name>` property](animation.md#the-eventanimationname-property) | `"Event.` in `assets/characters/CH_Lumen.glb` |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Lumen.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 186 |
| [World to screen and screen to world](camera.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 397; `View` at line 396 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 409 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 182 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 183 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 357 |
| [Markers and templates](levels.md#markers-and-templates) | `.spawn_prop` at `src/lib.rs` line 286 |
| [Level of detail by distance](lod.md#level-of-detail-by-distance-1) | `Lod` at `src/lib.rs` line 422; `lods_from_names` at line 191 |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](lod.md#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `src/lib.rs` line 776; `lods_from_names` at line 191 |
| [The `LodDistance` property](lod.md#the-loddistance-property) | `"LodDistance"` in `assets/props/PROP_Rock.glb` |
| [3D meshes, a camera and a light](#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 109; `Camera3d` at line 215 |
| [Billboards](#billboards) | `Billboard` at `src/lib.rs` line 241 |
| [Many copies of one mesh](#many-copies-of-one-mesh) | `Instances` at `src/lib.rs` line 228; `.repeated` at line 493 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 173 |
- **Engine types:** [`AnimationBlend`](reference.md#animationblend),
  [`AnimationEvent`](reference.md#animationevent),
  [`AnimationEvents`](reference.md#animationevents),
  [`AnimationPlayer`](reference.md#animationplayer),
  [`Billboard`](reference.md#billboard),
  [`BoneAttachment`](reference.md#boneattachment),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Clock`](reference.md#clock), [`Color`](reference.md#color),
  [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`FrameStats`](reference.md#framestats), [`Instances`](reference.md#instances),
  [`Lod`](reference.md#lod), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Skin`](reference.md#skin),
  [`SpriteAnimation`](reference.md#spriteanimation),
  [`SpriteSheet`](reference.md#spritesheet), [`TextureId`](reference.md#textureid),
  [`View`](reference.md#view). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/extras/assets/`, exported from `art/Extras.blend`
  ([From Blender to the PS2](BLENDER.md)). The build converts them ([Assets and file
  names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/extras/src/lib.rs`; `assets/` holds the fish, the rock and the crate;
`art/Extras.blend` is the source.

#### See also

- Guide: [More for models](models.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `models` example

#### What it shows

Richer 3D: smooth shading, a texture wrapped around a ball, and a mesh built from
differently coloured parts. The texture is made in code.

#### Picture

![The example models on screen](images/examples/models.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc models --run` |
| In a browser | `./x web models --run` |
| On a console | `./x ps2 models --release --run` |
| Its checks | `./x pc models --test`, `./x web models --test`, `./x ps2 models --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

7 checks (`./x pc models --test`); the program prints each with `ok` or `FAIL`:

- triangles are drawn
- flat ball is drawn in its colour
- smooth ball is drawn in its colour
- smooth shading blends between faces
- textured ball shows the picture's bands
- merged mesh keeps each part's colour
- background between the models

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 112 |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 191 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 31 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 117 |
| [3D meshes, a camera and a light](#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 91; `Camera3d` at line 86; `Light` at line 33 |
| [Materials](#materials) | `.textured` at `src/lib.rs` line 103 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 130 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Light`](reference.md#light), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/models/src/lib.rs`.

#### See also

- Guide: [Performance: 3D](performance.md#3d)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
