# Effects

How to add the things that make a picture lively: light that glows, and (as they are
built) particles, fog and moving water. Each section is one effect, independent of the
others: what to add to a game, step by step, and what it costs on a console.

| Effect | Add | Cost on a console |
|---|---|---|
| [A glow, fire, sparks, a beam](#glow-additive-and-subtractive-blending) | `Blend::Add` (component) beside a `Quad`, `Sprite` or `Mesh3d` | one register write where the mode changes; for meshes, a wait where it changes |
| [Dark smoke, shade, ink](#glow-additive-and-subtractive-blending) | `Blend::Subtract` | the same |

A game that adds none of this draws exactly what it drew before, and sends the graphics
chip exactly what it sent before.

## Glow: additive and subtractive blending

> **Not run on a console yet.** On a PC and in a browser these two modes are drawn by
> the software model of the graphics chip with arithmetic taken **from the chip's
> public documentation, not measured on a console**. Everything else the model draws
> was measured first. Until `examples/blends` has been run on a console (see
> [What is not confirmed](#what-is-not-confirmed)), a glow can come out a step
> brighter or darker on a console than on a PC, and `examples/mixes` has no console
> checksum.

Something see-through is normally mixed *over* what is behind it: half-clear red glass
in front of a white wall gives pink. That is wrong for light. A flame does not cover
the wall behind it, it adds its light to it. [`Blend`](reference.md#blend) says how a
thing is mixed with what is already drawn:

| `Blend` | What the screen gets | For |
|---|---|---|
| `Over` (the default) | the thing over the background, by its alpha | glass, water, smoke, every ordinary sprite |
| `Add` | background + thing × alpha, stopping at white | glows, fire, sparks, beams, lamps, magic |
| `Subtract` | background − thing × alpha, stopping at black | dark smoke, shade, ink, a vignette |

With `Add`, black adds nothing, so a picture on a black background needs no alpha at
all: the black simply is not there. With `Subtract`, black takes nothing away.

`examples/mixes` shows all three on rectangles, sprites and meshes, and checks each
pixel against the formula:

```sh
./x pc mixes --run        # or: ./x web mixes --run
```

### 1. A glowing rectangle or sprite

Put a `Blend` on the entity, next to its `Quad` or `Sprite`. Nothing else changes:

```rust
use bevy_ps2::{Blend, Color, Quad, Sprite};

// A beam of light: its colour is added to whatever it crosses.
commands.spawn((
    Quad { size: Vec2::new(300.0, 6.0), color: Color(90, 60, 20) },
    Blend::Add,
    Transform::from_xyz(0.0, 40.0, 5.0),
));

// A soft round glow from a picture: bright in the middle, black (or clear) at the rim.
commands.spawn((
    Sprite::new(glow_picture, Vec2::splat(96.0)),
    Blend::Add,
    Transform::from_xyz(120.0, -30.0, 5.0),
));
```

- A `Quad` adds (or takes away) its `color` in full. To make it fainter, make the
  colour darker: half the numbers is half the glow.
- A `Sprite` adds its texels times its `tint`, by the texture's alpha times its
  `opacity`. Fade a glow out by lowering `opacity`.
- The layer rule is the one for all 2D: a higher `translation.z` is drawn later. A glow
  lights what was drawn before it, so give it a higher `z` than what it should light.
  Among glows the order does not matter: adding gives the same sum either way.
- Several glows on one spot add up, and each channel stops at full brightness. Keep
  the colours of things that overlap a lot dark (sparks: 40 to 80 a channel), or the
  middle burns out to white, which is sometimes exactly what is wanted.

### 2. A glowing mesh

The same component beside a [`Mesh3d`](reference.md#mesh3d):

```rust
use bevy_ps2::{Blend, Color, Mesh, Mesh3d};

// The light of a lamp: a ball that is added to what is behind it.
let ball = meshes.add(Mesh::sphere(0.6, 8, 12));
let mut halo = Mesh3d::new(ball, Color(120, 90, 30));
halo.unlit = true;        // its own colour, whatever the lights do
halo.opacity = 200;       // how much of it is added
commands.spawn((halo, Blend::Add, Transform::from_xyz(2.0, 1.5, -3.0)));
```

A mesh with `Blend::Add` or `Blend::Subtract` is see-through, whatever its
`alpha_mode` says. The rules for see-through meshes hold for it:

- It is drawn after every solid mesh, with the other see-through ones, farthest first.
- It is hidden by solid things in front of it (the depth test is on) and it hides
  nothing itself (it does not write depth): two glows that cross both show.
- How much is added is the texture's alpha times `opacity`. `AlphaMode::Cutout` still
  leaves out the pixels below its number.
- Mark it `unlit` unless the glow should be shaded by the lights like a solid thing.
- A closed shape adds its front only (its back faces are not drawn). Set
  `double_sided` to add both, which doubles the glow where they overlap.

### 3. From Blender

Give the **object** a custom property named `Blend` with the text `add` (or
`subtract`): Object Properties → Custom Properties → New, then the gear to set the
name and the type "String". The object's meshes arrive with the `Blend` component.
Give its material an Emission shader as well, so that it is unlit. More in
[From Blender to the PS2](BLENDER.md#glows).

### What it costs

The mode is one register of the graphics chip, and the engine writes it only where the
mode changes from one thing to the next:

- **2D**: one register write when a quad or sprite with another `Blend` follows, and
  one to put ordinary mixing back. Give glows that belong together neighbouring `z`
  values and they share one write.
- **3D**: the same write, but before it the engine must wait until the vector unit has
  drawn everything queued so far (the same wait a see-through mesh at the edge of the
  view already causes). Glows that follow each other, far to near, share it; a glow
  between two panes of glass costs two.
- Filling pixels costs what any see-through thing costs: the chip reads each pixel
  before it writes it. A screen-sized glow is a screen of blended pixels.

None of this has been timed on a console yet.

### What is not confirmed

The graphics chip mixes a pixel by one formula, per colour channel:

```text
((A - B) * C >> 7) + D
```

A, B and D are each the source colour, the destination colour or zero; C is an alpha,
where 0x80 means 1.0. Ordinary transparency is `(source − destination) × alpha +
destination`, and the software model's version of that was measured on a console.
`Add` is `(source − 0) × alpha + destination` and `Subtract` is `(0 − source) × alpha +
destination`. For those two the model follows the public documentation of the chip:

| | The model does | Known from |
|---|---|---|
| The formula and which input each setting chooses | as above | documentation |
| Rounding of the product | shifted down 7 bits, towards minus infinity | measured for `Over`; assumed the same for the others |
| A result above 255 or below 0 | stops at 255 or 0 (the engine always sets "clamp") | documentation |
| The alpha left in the picture | the source's | measured for `Over` |

`examples/blends` is the measurement: 14 grids of 512 blended cells each (every
combination of eight source values, eight alphas and eight destination values, with
and without a texture, with the alpha coming from the texture and from the corner),
each read back and compared with the formula. On a PC it compares the model with
itself and passes. Run on a console it lists every pixel that differs. Until then:

- pictures with `Add` and `Subtract` are the model's, and `mixes` prints its checksum
  as such;
- a game that uses neither is not affected in any way.
