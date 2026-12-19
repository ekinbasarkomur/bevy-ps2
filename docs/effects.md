# Effects

How to add the things that make a picture lively: light that glows, fog, moving water, and (as
they are built) particles. Each section is one effect, independent of the
others: what to add to a game, step by step, and what it costs on a console.

| Effect | Add | Cost on a console |
|---|---|---|
| [A glow, fire, sparks, a beam](#glow-additive-and-subtractive-blending) | `Blend::Add` (component) beside a `Quad`, `Sprite` or `Mesh3d` | one register write where the mode changes; for meshes, a wait where it changes |
| [Dark smoke, shade, ink](#glow-additive-and-subtractive-blending) | `Blend::Subtract` | the same |
| [Fog by distance](#fog) | the `Fog` resource | not measured; see the section |
| [Water, lava, a conveyor belt](#water-and-other-moving-textures) | `UvScroll` (component) beside a `Mesh3d` | not measured; see the section |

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
## Fog

Fog by distance: the further a mesh is from the camera, the more of one colour it
takes, until it is that colour and nothing else. It hides the far end of a level, gives
depth to a long view, and with the sky's horizon in the same colour it makes the ground
melt into the sky. `examples/mist` is the place to copy from:

```sh
./x pc mist --run        # or: ./x web mist --run
```

> **Not run on a console yet.** Fog passes its checks on a PC and on the web and
> compiles for the console. How the graphics chip mixes the fog's colour in and how it
> steps fog across a triangle are taken from open documentation, not measured; the
> picture on a console may differ by a step of colour until they have been. On a console
> fogged meshes are, for now, drawn by the main CPU instead of the vector unit (see
> [What it costs](#what-fog-costs)).

### 1. Switch it on

Fog is one resource: a colour, the distance where it begins and the distance where
nothing else is left, in metres from the camera.

```rust
use bevy_ps2::{Color, Fog};

const MIST: Color = Color(168, 178, 190);

App::new()
    .add_plugins(Ps2Plugin)
    .insert_resource(Fog::new(MIST, 8.0, 30.0))
    // ...
```

Every mesh is fogged from then on, lit or baked, textured or not, see-through or solid.
Remove the resource (`commands.remove_resource::<Fog>()`) to switch it off again, or
change its fields at any time: a `start` and `end` that close in over a few seconds make
weather.

### 2. Make the horizon join

The [`Sky`](reference.md#sky) is not fogged, and neither is the
[`ClearColor`](reference.md#clearcolor). Give the fog the colour the sky has at the
horizon, and where the level fades out the sky takes over without a seam:

```rust
app.insert_resource(ClearColor(MIST))
    .insert_resource(Sky::new(Color(70, 100, 150), MIST, MIST))
    .insert_resource(Fog::new(MIST, 8.0, 30.0));
```

Set the camera's `far` at or a little beyond the fog's `end`: what is further away is
all one colour anyway, and need not be drawn.

### 3. Leave something out

An entity with `NoFog` beside its `Mesh3d` is drawn as if there were no fog: a beacon
that must be seen from anywhere, a pickup's marker, or a sky dome and far mountains
that are meshes of their own.

```rust
commands.spawn((Mesh3d::new(beacon, Color(255, 220, 40)), NoFog, Transform::from_xyz(-2.0, 1.5, -24.0)));
```

From Blender: a custom property `NoFog` on the object
([From Blender to the PS2](BLENDER.md#behaviour-custom-properties)).

2D things (quads, sprites, text) are never fogged.

### 4. Cut long surfaces into pieces

Fog is worked out at the corners of triangles and blended in between, the way light is.
A floor made of one triangle that runs from your feet to the far distance has "no fog"
at one corner and "all fog" at another, and a straight blend between the two is not
what the middle should look like. Give floors and long walls an edge every few metres
(`examples/mist` uses ground pieces of four metres). A level cut into tiles for baked
light is already fine.

### How it works

- The distance is the mesh corner's depth straight ahead of the camera, not the length
  of the line of sight. That number is there anyway, so fog costs the vector unit
  almost nothing; the price is that turning on the spot changes the fog at the edges of
  the picture a little.
- A corner gets a fog value from 255 (nearer than `start`: no fog) to 0 (beyond `end`).
  The graphics chip steps the value across the triangle and shows, per colour channel,
  `(colour × value + fog colour × (256 − value)) / 256`, after the texture and before
  see-through mixing. A value of 255 is therefore 255 parts in 256: with fog on, the
  nearest things can be one step darker or lighter than without.
- A [`BlobShadow`](reference.md#blobshadow) fades with distance as the ground under it
  does.

### What fog costs

| | Per fogged triangle | State |
|---|---|---|
| PC and web | nothing you would notice | works today |
| Console, today | **the main CPU draws every fogged mesh**, which is several times slower than the vector unit for the same triangles (not measured) | compiles; not run |
| Console, once the new vector-unit programs are checked | 73 cycles instead of 70 (one white light or baked), 85 instead of 82 (coloured lights): counted by hand | written, not assembled |

A game without the `Fog` resource runs exactly the code it ran before: same programs,
same packets, same speed.

The vector unit needs two more programs for fog (`mesh_fog.vsm`, `mesh_lit_fog.vsm`).
Their sources are in the repository, but they were written without an assembler or a
console at hand, so they are not built into the engine yet. Until someone has assembled
them and seen them match their Rust references bit for bit on a console, the console
build keeps fogged meshes away from the vector unit. Plan a fogged console scene with
that in mind, or wait for the release that says it is done.

## Water and other moving textures

A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a
waterfall. The mesh stays as it is; a number is added to its texture coordinates when it
is drawn. The pond in `examples/mist` does it.

> **Not run on a console yet.** It passes its checks on a PC and on the web and
> compiles for the console, where such a mesh is, for now, drawn by the main CPU (see
> [What it costs](#what-a-moving-texture-costs)).

### 1. A mesh with a repeating texture

Any textured mesh will do. Its texture must repeat, which is what `Mesh3d` does unless
you set `repeat` to false, and should tile: its left edge must continue its right edge
(and top continue bottom, if it moves that way).

```rust
let water = display.load_image_asset("water.qoi").expect("water.qoi");
let mut pond = Mesh3d::new(pond_mesh, Color(255, 255, 255)).textured(water);
pond.unlit = true;
```

### 2. Add `UvScroll`

```rust
use bevy_ps2::UvScroll;

// A quarter of the texture's width a second across, a tenth of its height down.
commands.spawn((pond, UvScroll::new(Vec2::new(0.25, 0.1)), Transform::default()));
```

`speed` is in turns of the texture a second: 1.0 slides the whole picture past once a
second. The picture moves towards smaller texture coordinates; a negative speed moves it
the other way. Change `speed` at any time (a belt that stops, a river that rises).

From Blender, two custom properties on the object do the same: `ScrollU` and `ScrollV`,
each a speed in turns a second
([From Blender to the PS2](BLENDER.md#behaviour-custom-properties)).

### 3. Or place the texture yourself

`UvScroll` has a second field, `offset`: what is added to the texture coordinates right
now. With `speed` at zero nothing moves by itself and the game writes `offset`: a dial,
a scrolling display, an animation in steps.

```rust
fn tick(mut dials: Query<&mut UvScroll, With<Dial>>, score: Res<Score>) {
    for mut dial in &mut dials {
        dial.offset.x = score.0 as f32 / 10.0;   // a strip of ten digits
    }
}
```

The engine keeps `offset` within 0..1 each way (−0.25 becomes 0.75): a whole turn of a
repeating texture changes nothing, and it keeps the coordinates within what the
graphics chip can address. That limit is about 2047 texels from the texture's corner,
whatever the texture's size: a mesh's own coordinates times the texture's width, plus
one more width for the offset, must stay under it. A 64-texel water texture can repeat
30 times across one mesh; a 256-texel one, 7 times.

### What a moving texture costs

| | | State |
|---|---|---|
| PC and web | nothing you would notice | works today |
| Console, today | **the main CPU draws the mesh** instead of the vector unit | compiles; not run |
| Console, once the new vector-unit programs are checked | the offset rides on instructions that are there anyway; the program is the one fog uses, 73 cycles a triangle instead of 70 (85 instead of 82 with coloured lights): counted by hand | written, not assembled |

A game without a `UvScroll` pays nothing: the one system that moves the offsets finds
none and returns. A `UvScroll` whose offset is zero (at rest) is drawn by the ordinary
program, like any other mesh.
