# Materials

Category: [Features](README.md) › Drawing 3D and models

## What it is

How a mesh looks is set by the fields of its `Mesh3d`: a colour, a texture that repeats
or stops at its edge, smooth or flat shading, cut-out or see-through alpha, both sides
drawn, colours per corner, or no lighting at all. There is no separate material type. A
material made in Blender arrives as these same fields.

## Turn it on

Set the fields of a [`Mesh3d`](../reference.md#mesh3d) in code, or set up the material
in Blender and export the scene. Nothing is switched on.

## Smallest example

```rust
// A pane of glass: see-through, seen from both sides.
let mut pane = Mesh3d::new(quad, Color(170, 220, 255));
pane.alpha_mode = AlphaMode::Blend;
pane.opacity = 110;
pane.double_sided = true;
commands.spawn((pane, Transform::from_xyz(0.0, 1.0, 0.0)));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `color` | | Multiplied with the texture and the mesh's face or corner colours; white leaves them unchanged |
| `texture` | `None` | A picture wrapped over the mesh, which needs texture coordinates |
| `smooth` | `false` | Shade smoothly across faces instead of each face flat |
| `alpha_mode` | `Opaque` | [`AlphaMode`](../reference.md#alphamode): `Opaque`, `Cutout(u8)` (leaves, fences) or `Blend` (glass, water) |
| `opacity` | 255 | How solid the mesh is, with `AlphaMode::Blend` or a [`Blend`](../reference.md#blend) beside it |
| `repeat` | `true` | Texture coordinates outside 0..1 tile the texture, or stop at its edge |
| `double_sided` | `false` | Draw triangles seen from behind too |
| `unlit` | `false` | Ignore every light and show the colours exactly as they are: [baked light](baked-light.md) |
| `Mesh::with_corner_colors`, `with_face_colors` | | Vertex painting: a colour per corner or per triangle |

## Blender properties

Materials themselves are set up with Blender's shader nodes, not with properties. Three
object properties change how a mesh is drawn:

- [`Blend`](../properties/Blend.md): added to, or taken away from, what is behind it.
- [`ScrollU`](../properties/ScrollU.md), [`ScrollV`](../properties/ScrollV.md): the
  texture slides.
- [`NoFog`](../properties/NoFog.md): the fog leaves it alone.

## Example program

- [`gallery`](../examples/gallery.md): five Blender props: vertex colours, a texture,
  several materials on one mesh, see-through glass, a cut-out seen from both sides.
- [`scene`](../examples/scene.md): a repeating texture, a cut-out fence, a see-through
  pond and vertex colours in one level.
- [`models`](../examples/models.md): smooth shading and a texture, set in code.

## Cost and limits

- Console status: **run on a real PlayStation 2** (cut-out and see-through alpha,
  repeating textures, double-sided, unlit, vertex colours).
- See-through meshes are sorted and drawn last, farthest first: keep them few and small
  on screen. Cut-outs cost almost nothing extra.
- A texture has sides that are powers of two; the converter resizes others, to at most
  256 a side by default, and reduces them to 256 colours.
- Roughness, metal and normal maps are not carried over: the console lights each corner
  of a triangle once. Textures on meshes are not smoothed.
- Several materials on one Blender mesh become one `Mesh3d` each.

## Guide and reference

- Guide: [From Blender to the PS2: Materials](../BLENDER.md#materials),
  [What carries over](../BLENDER.md#what-carries-over)
- Reference: [`Mesh3d`](../reference.md#mesh3d),
  [`AlphaMode`](../reference.md#alphamode), [`Mesh`](../reference.md#mesh)
- Related features: [3D meshes, a camera and a light](meshes.md),
  [Baked light](baked-light.md), [Blend modes: glow and shade](blend-modes.md),
  [Textures that move](moving-textures.md)
