# 3D meshes, a camera and a light

Category: [Features](README.md) › Drawing 3D and models

## What it is

A `Mesh` is triangles in space; a `Mesh3d` draws one at its entity's place, seen through
a `Camera3d` and shaded by one white `Light`. Meshes are made in code (a box, a ball,
your own corners), read from an OBJ file, or come with a
[scene from Blender](scenes-from-blender.md).

## Turn it on

Spawn a [`Camera3d`](../reference.md#camera3d): that turns 3D on, and with it the depth
buffer. Add meshes to the [`Meshes`](../reference.md#meshes) resource and spawn a
[`Mesh3d`](../reference.md#mesh3d) for each thing to draw. The
[`Light`](../reference.md#light) resource is there without asking.

## Smallest example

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

## Settings and defaults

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

## Blender properties

None: this is set in code. A Blender level brings its own meshes, camera and sun: see
[Scenes from Blender](scenes-from-blender.md).

## Example program

- [`cubes`](../examples/cubes.md): lit cubes, a camera and a depth buffer, text on top.
- [`models`](../examples/models.md): flat and smooth shading, a textured ball, a mesh
  merged from coloured parts.
- [`assets`](../examples/assets.md): a model loaded from an OBJ file by name.

## Used in

Every example in which `Mesh3d`, `Camera3d` or `Light` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Mesh3d` at `examples/aim/src/lib.rs` line 217; `Camera3d` at line 243 |  |
| [`aim-targets`](../examples/aim-targets.md) | `Mesh3d` at `examples/aim-targets/src/lib.rs` line 355; `Camera3d` at line 184 |  |
| [`assets`](../examples/assets.md) | `Mesh3d` at `examples/assets/src/lib.rs` line 83; `Camera3d` at line 70 |  |
| [`auto-lod`](../examples/auto-lod.md) | `Mesh3d` at `examples/auto-lod/src/lib.rs` line 116; `Camera3d` at line 107 |  |
| [`bigvram`](../examples/bigvram.md) | `Mesh3d` at `examples/bigvram/src/lib.rs` line 147; `Camera3d` at line 142 |  |
| [`bumps`](../examples/bumps.md) | `Mesh3d` at `examples/bumps/src/lib.rs` line 278; `Camera3d` at line 352 |  |
| [`cameras`](../examples/cameras.md) | `Mesh3d` at `examples/cameras/src/lib.rs` line 196; `Camera3d` at line 228 |  |
| [`climb`](../examples/climb.md) | `Mesh3d` at `examples/climb/src/lib.rs` line 203; `Camera3d` at line 245 |  |
| [`cubes`](../examples/cubes.md) | `Mesh3d` at `examples/cubes/src/lib.rs` line 60; `Camera3d` at line 55; `Light` at line 39 |  |
| [`debugs`](../examples/debugs.md) | `Mesh3d` at `examples/debugs/src/lib.rs` line 138; `Camera3d` at line 163 |  |
| [`display`](../examples/display.md) | `Mesh3d` at `examples/display/src/lib.rs` line 107; `Camera3d` at line 103; `Light` at line 88 |  |
| [`dusk`](../examples/dusk.md) | `Mesh3d` at `examples/dusk/src/lib.rs` line 124; `Camera3d` at line 188 |  |
| [`embers`](../examples/embers.md) | `Mesh3d` at `examples/embers/src/lib.rs` line 202; `Camera3d` at line 227 |  |
| [`extras`](../examples/extras.md) | `Mesh3d` at `examples/extras/src/lib.rs` line 109; `Camera3d` at line 215 |  |
| [`feet`](../examples/feet.md) | `Mesh3d` at `examples/feet/src/lib.rs` line 169; `Camera3d` at line 226 |  |
| [`fog`](../examples/fog.md) | `Mesh3d` at `examples/fog/src/lib.rs` line 115; `Camera3d` at line 95 |  |
| [`gallery`](../examples/gallery.md) | `Mesh3d` at `examples/gallery/src/lib.rs` line 253 |  |
| [`gleamway`](../examples/gleamway.md) | `Mesh3d` at `examples/gleamway/src/world.rs` line 405; `Camera3d` at line 351 |  |
| [`hopper`](../examples/hopper.md) | `Camera3d` at `examples/hopper/src/lib.rs` line 183 |  |
| [`lantern`](../examples/lantern.md) | `Mesh3d` at `examples/lantern/src/lib.rs` line 197; `Camera3d` at line 312 |  |
| [`layers`](../examples/layers.md) | `Mesh3d` at `examples/layers/src/lib.rs` line 117; `Camera3d` at line 136 |  |
| [`ledges`](../examples/ledges.md) | `Mesh3d` at `examples/ledges/src/lib.rs` line 213; `Camera3d` at line 253 |  |
| [`levels`](../examples/levels.md) | `Mesh3d` at `examples/levels/src/lib.rs` line 230 |  |
| [`mist`](../examples/mist.md) | `Mesh3d` at `examples/mist/src/lib.rs` line 143; `Camera3d` at line 124 |  |
| [`mixes`](../examples/mixes.md) | `Mesh3d` at `examples/mixes/src/lib.rs` line 110; `Camera3d` at line 215 |  |
| [`models`](../examples/models.md) | `Mesh3d` at `examples/models/src/lib.rs` line 91; `Camera3d` at line 86; `Light` at line 33 |  |
| [`motor`](../examples/motor.md) | `Mesh3d` at `examples/motor/src/lib.rs` line 276; `Camera3d` at line 341 |  |
| [`rally`](../examples/rally.md) | `Mesh3d` at `examples/rally/src/lib.rs` line 407; `Camera3d` at line 211; `Light` at line 101 |  |
| [`scene`](../examples/scene.md) | `Mesh3d` at `examples/scene/src/lib.rs` line 250; `Camera3d` at line 106 |  |
| [`stress`](../examples/stress.md) | `Mesh3d` at `examples/stress/src/lib.rs` line 202; `Camera3d` at line 108 |  |
| [`sweeps`](../examples/sweeps.md) | `Mesh3d` at `examples/sweeps/src/lib.rs` line 206; `Camera3d` at line 231 |  |
| [`targets`](../examples/targets.md) | `Mesh3d` at `examples/targets/src/lib.rs` line 242; `Camera3d` at line 300 |  |
| [`tweens`](../examples/tweens.md) | `Mesh3d` at `examples/tweens/src/lib.rs` line 290; `Camera3d` at line 285 |  |
| [`walker`](../examples/walker.md) | `Mesh3d` at `examples/walker/src/lib.rs` line 250; `Camera3d` at line 293 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2**. Vertex work runs on the vector unit
  at 70 cycles a triangle; `models` (900 lit triangles) takes 2.5 ms a frame there.
- Each mesh has a fixed cost (16 quadwords per batch of up to 110 triangles), so 100
  small meshes cost more than one mesh with the same triangles. A mesh out of view is
  skipped before any per-triangle work.
- A mesh that reaches the near distance or the edge of what the graphics chip can draw
  is also gone through on the main CPU: cut a large ground into tiles of 10 to 20 metres.

## Guide and reference

- Guide: [Performance: 3D](../performance.md#3d),
  [Reference: 3D](../reference.md#3d)
- Reference: [`Camera3d`](../reference.md#camera3d), [`Light`](../reference.md#light),
  [`Mesh`](../reference.md#mesh), [`Meshes`](../reference.md#meshes),
  [`Mesh3d`](../reference.md#mesh3d), [`ObjError`](../reference.md#objerror)
- Related features: [Materials](materials.md),
  [Coloured lights for what moves](coloured-lights.md),
  [Many copies of one mesh](instances.md)
