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
