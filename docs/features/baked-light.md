# Baked light

Category: [Features](README.md) › Lighting and effects

## What it is

The light a level stands in does not change, so it is worked out once in Blender and
stored in the level's vertex colours. The console then shows those colours exactly as
painted: soft shadows, pools of lamp light, dark corners, in any colours, at no cost per
frame. A texture is multiplied in.

## Turn it on

In Blender, give the level's materials an **Emission** shader instead of the Principled
BSDF. Such a material arrives as an unlit mesh; nothing is needed in code. For a mesh
made in code, set [`Mesh3d::unlit`](../reference.md#mesh3d).

## Smallest example

In Blender:

1. Paint the level's corners (Vertex Paint mode), or light the scene and bake it:
   Render Properties → Cycles → Bake, Bake Type **Diffuse**, Target **Active Color
   Attribute**.
2. Material: **Color Attribute → Emission → Material Output**. Over a texture: Image
   Texture and Color Attribute into a **Mix** node (Multiply), then Emission.
3. Export and load the level as always.

In code, for a mesh made there:

```rust
let mesh = meshes.add(Mesh::cube(1.0).with_corner_colors(colors));
let mut part = Mesh3d::new(mesh, Color(255, 255, 255));
part.unlit = true;
commands.spawn((part, Transform::default()));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Mesh3d::unlit` | `false` | Ignore every light and show the colour, the corner colours and the texture as they are |
| `Mesh::with_corner_colors(Vec<Color>)` | | A colour per corner of a mesh made in code |
| Emission shader (Blender) | | The material is baked: what Blender's viewport shows is what is exported. Leave its Strength at 1 |
| Exporter: Vertex Color → Use Vertex Color | must be "Active" | Exports the active colour attribute |

## Blender properties

None: it is the material's Emission shader that says so, not a custom property. See
[`LVL_<Name>`](../properties/LVL.md) for where a level's collection goes.

## Example program

- [`dusk`](../examples/dusk.md): a yard whose materials are Emission shaders: a lamp's
  warm pool on the paving, the dark foot of the walls, the paving texture multiplied in.
- [`lantern`](../examples/lantern.md): a baked level made in code, which takes no light
  from the point light beside it.

## Used in

Every example in which `.unlit` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](../examples/cameras.md) | `.unlit` at `examples/cameras/src/lib.rs` line 207 |  |
| [`embers`](../examples/embers.md) | `.unlit` at `examples/embers/src/lib.rs` line 204 |  |
| [`fog`](../examples/fog.md) | `.unlit` at `examples/fog/src/lib.rs` line 116 |  |
| [`lantern`](../examples/lantern.md) | `.unlit` at `examples/lantern/src/lib.rs` line 198 |  |
| [`mist`](../examples/mist.md) | `.unlit` at `examples/mist/src/lib.rs` line 144 |  |
| [`mixes`](../examples/mixes.md) | `.unlit` at `examples/mixes/src/lib.rs` line 112 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2**. `dusk` (a baked level of 900
  triangles, three things under coloured lights, two blob shadows, a sky) takes 4.5 ms a
  frame there.
- A baked mesh costs what a mesh under the white light costs: 70 cycles a triangle on
  the vector unit, and nothing per frame for the light itself.
- Light is stored per corner and blended across each triangle, so it is as fine as the
  mesh: cut a floor into tiles of a metre or two where a shadow's edge should show.
- Baked meshes are not touched by suns, the ambient or point lights. What moves cannot
  be baked: light it with [coloured lights](coloured-lights.md).
- On a console and on a PC, baked untextured surfaces are the same pixels; baked colour
  over a texture can differ by a step or two per channel.

## Guide and reference

- Guide: [Light, shadows and sky: 1. Bake the level's light in Blender](../lighting.md#1-bake-the-levels-light-in-blender),
  [From Blender to the PS2: Baked light](../BLENDER.md#baked-light)
- Reference: [`Mesh3d`](../reference.md#mesh3d), [`Mesh`](../reference.md#mesh),
  [`Light`](../reference.md#light)
- Related features: [Coloured lights for what moves](coloured-lights.md),
  [Materials](materials.md), [Blob shadows](blob-shadows.md)
