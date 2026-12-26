# Effects

How to add the things that make a picture lively: light that glows, particles, fog and
moving water. Each section is one effect, independent of the
others: what to add to a game, step by step, and what it costs on a console.

| Effect | Add | Cost on a console |
|---|---|---|
| [A glow, fire, sparks, a beam](#glow-additive-and-subtractive-blending) | `Blend::Add` (component) beside a `Quad`, `Sprite` or `Mesh3d` | one register write where the mode changes; for meshes, a wait where it changes |
| [Dark smoke, shade, ink](#glow-additive-and-subtractive-blending) | `Blend::Subtract` | the same |
| [Sparks, fire, dust, a burst](particles.md#particles-1) | an `Emitter` (component) | 3 register writes a particle, 5 with a picture; not timed on a console yet |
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
[From Blender to the PS2](#glows-the-blender-side).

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
melt into the sky. `examples/mist` is the place to copy from, and `examples/fog` shows
a world-sized view (blocks out to 100 metres, the fog changed while it runs):

```sh
./x pc mist --run        # or: ./x web mist --run
./x pc fog --run
```

> **Not run on a console yet.** Fog passes its checks on a PC and on the web, and the
> console build links. On a console fogged meshes go to the vector unit, through two
> programs of their own; those programs were checked on a PC on a model of the vector
> unit, not on the chip. How the graphics chip mixes the fog's colour in and how it
> steps fog across a triangle are taken from open documentation, not measured; the
> picture on a console may differ by a step of colour until they have been (see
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

The three numbers are all there is to set, and any values work: a thin haze over a big
world (`Fog::new(grey, 45.0, 95.0)` with the camera's `far` at 100), thick fog in a
cave (`Fog::new(dark, 3.0, 12.0)`), a coloured one for a poisoned swamp. The fog is a
straight line over distance between `start` and `end`: that is the one kind the
graphics chip does in hardware, at no cost per pixel. (A curved fog, thinning out
slowly, would need more work per corner on the vector unit; it is not offered.)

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
([From Blender to the PS2](blender-properties.md#behaviour-custom-properties)).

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
| Console | the vector unit: 73 cycles a triangle instead of 70 (one white light or baked), 85 instead of 82 (coloured lights), on a model of the vector unit; the frame time is not measured | built; not run |

A game without the `Fog` resource runs the code it ran before: same programs, same
packets, same speed, and its program does not carry the fog programs.

The vector unit runs fogged meshes with two more programs (`mesh_fog.vsm`,
`mesh_lit_fog.vsm`, 1.8 KB together). The first frame with fog loads them, behind the
two it always has; until then (one frame) fogged meshes are drawn by the main CPU. They
are assembled, and on a PC the engine's tests run their bytes on a model of the vector
unit and find them equal to their Rust references word for word. They have not run on a
console: `console-todo/fog.md` says what to run there.

## Water and other moving textures

A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a
waterfall. The mesh stays as it is; a number is added to its texture coordinates when it
is drawn. The pond in `examples/mist` does it.

> **Not run on a console yet.** It passes its checks on a PC and on the web and
> links for the console, where such a mesh goes to the vector unit in a game with fog
> and is drawn by the main CPU in one without (see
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
([From Blender to the PS2](blender-properties.md#behaviour-custom-properties)).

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
| Console, in a game with fog | the offset rides on instructions that are there anyway; the program is the one fog uses, 73 cycles a triangle instead of 70 (85 instead of 82 with coloured lights), on a model of the vector unit | built; not run |
| Console, in a game without fog | **the main CPU draws the mesh** instead of the vector unit: the programs are loaded by the fog only (the scene loader names `UvScroll`, so loading them for moving textures would put them into every game with scenes) | built; not run |

A game without a `UvScroll` pays nothing: the one system that moves the offsets finds
none and returns. A `UvScroll` whose offset is zero (at rest) is drawn by the ordinary
program, like any other mesh.

## Glows: the Blender side

A flame, a lamp's halo or a beam of light does not cover what is behind it: its light
is added to it. Blender has no material setting that says so and survives the export,
so the rule is one custom property on the **object**:

> **`Blend`** = **`add`** (Object properties → Custom Properties → New; click the gear,
> name it `Blend`, set its type to **String** and its value to `add`).

Every mesh of that object is then added to what is behind it
([`Blend::Add`](reference.md#blend)). `subtract` takes it away instead, for dark smoke
or a patch of shade. Three things go with it:

- Give the object's material an **Emission** shader (see [Baked light](lighting.md#baked-light-the-blender-side)),
  so that it shows its own colour whatever the game's lights do.
- Black adds nothing, so a glow needs no alpha: paint or texture it bright in the
  middle and black at the rim. Its base colour's alpha (or the texture's) still scales
  how much is added.
- The object is see-through to the engine whatever the material's render method says:
  drawn after the solid things, hidden by what is in front of it, and hiding nothing.
  Several materials on the object all glow; split the object if only a part should.

Blender's viewport shows such an object as an ordinary solid one: what it will look
like is seen in the game (`./x pc <game> --run`). This rule is checked by a unit test
of the scene reader, not yet by an exported `.blend`, and blending by adding has not
been run on a console yet (see
[Effects](#glow-additive-and-subtractive-blending)).

## The features of this chapter, one by one

### Fog by distance

#### What it is

The further a mesh is from the camera, the more of one colour it takes, until it is that
colour and nothing else. Fog hides the far end of a level and gives depth to a long view;
with the sky's horizon in the same colour, the ground melts into the sky.

#### Turn it on

Insert the [`Fog`](reference.md#fog) resource; remove it to switch fog off again. A
game without a `Fog` has none of this code: it costs nothing unless used.

#### Smallest example

```rust
use bevy_ps2::{Color, Fog};

const MIST: Color = Color(168, 178, 190);

App::new()
    .add_plugins(Ps2Plugin)
    .insert_resource(Fog::new(MIST, 8.0, 30.0))   // colour, start and end in metres
```

#### Settings and defaults

There are no defaults: `Fog::new` takes all three. Change the fields at any time.

| Setting | What it is |
|---|---|
| `color` | What things fade into. Use the [`Sky`](reference.md#sky)'s horizon colour to join the sky |
| `start` | Metres from the camera where fog begins |
| `end` | Metres from the camera where nothing but the fog's colour is left |
| [`NoFog`](reference.md#nofog) (component) | On a mesh: the fog leaves it alone |

#### Blender properties

- [`NoFog`](#the-nofog-property): the object keeps its colour at any distance.

Fog itself is not set in Blender: the game inserts the resource.

#### Example program

- [`fog`](#the-fog-example): blocks out to 100 metres, the fog changed while it runs.
- [`mist`](#the-mist-example): fog with a sky, a beacon with `NoFog`, and moving water.

#### Used in

Every example in which `Fog` or `NoFog` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`fog`](#the-fog-example) | `Fog` at `examples/fog/src/lib.rs` line 136 |  |
| [`mist`](#the-mist-example) | `Fog` at `examples/mist/src/lib.rs` line 233; `NoFog` at line 166 |  |
| `surfaces` | `Fog` at `examples/surfaces/src/lib.rs` line 176; `NoFog` at line 206 |  |
| [`vu1test`](measuring.md#the-vu1test-example) | `Fog` at `examples/vu1test/src/lib.rs` line 252 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. There fogged meshes go
  to the vector unit through two programs of their own (1.8 KB, loaded on the first
  frame with fog); they were checked on a model of the vector unit, not on the chip.
- The fog is a straight line over distance between `start` and `end`, worked out at the
  corners of triangles: cut long floors and walls into pieces of a few metres.
- The `Sky`, the `ClearColor` and everything 2D are not fogged.

#### Guide and reference

- Guide: [Effects: Fog](#fog)
- Reference: [`Fog`](reference.md#fog), [`NoFog`](reference.md#nofog)
- Related features: [A sky](lighting.md#a-sky), [Textures that move](#textures-that-move)

### Textures that move

#### What it is

A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a
waterfall. The mesh stays as it is; a number is added to its texture coordinates when it
is drawn. The game can also place the texture itself, for a dial or a display that
scrolls in steps.

#### Turn it on

Put a [`UvScroll`](reference.md#uvscroll) beside a textured
[`Mesh3d`](reference.md#mesh3d) whose texture repeats (which is what `Mesh3d` does
unless `repeat` is set to false). From Blender, the object properties `ScrollU` and
`ScrollV` do the same. A game without a `UvScroll` pays nothing: the one system that
moves the offsets finds none and returns.

#### Smallest example

```rust
use bevy_ps2::UvScroll;

let water = display.load_image_asset("water.qoi").expect("water.qoi");
let mut pond = Mesh3d::new(pond_mesh, Color(255, 255, 255)).textured(water);
pond.unlit = true;
// A quarter of the texture's width a second across, a tenth of its height down.
commands.spawn((pond, UvScroll::new(Vec2::new(0.25, 0.1)), Transform::default()));
```

#### Settings and defaults

| Setting | Default (`UvScroll::new(speed)`) | What it is |
|---|---|---|
| `speed` | | Turns of the texture a second, across and down: 1.0 slides the whole picture past once a second. The picture moves towards smaller texture coordinates; a negative speed moves it the other way |
| `offset` | (0, 0) | What is added to the texture coordinates right now. Moved along by `speed`; with `speed` at zero, written by the game. The engine keeps it within 0..1 (−0.25 becomes 0.75) |

Change `speed` at any time: a belt that stops, a river that rises.

#### Blender properties

- [`ScrollU`](#the-scrollu-property): widths of the texture a second, across.
- [`ScrollV`](#the-scrollv-property): heights of the texture a second, down.

#### Example program

- [`mist`](#the-mist-example): a pond whose texture slides; the checks move it by
  hand, a sixteenth of a turn at a time, and read the texel under one pixel.

#### Used in

Every example in which `UvScroll` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`mist`](#the-mist-example) | `UvScroll` at `examples/mist/src/lib.rs` line 200 |  |
| `surfaces` | `UvScroll` at `examples/surfaces/src/lib.rs` line 205 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and on the web.
- On a console, in a game with [fog](#fog-by-distance), such a mesh goes to the vector unit with
  the program fog uses: 73 cycles a triangle instead of 70 (85 instead of 82 with
  coloured lights), counted on a model of the vector unit. In a game **without** fog
  the main CPU draws the mesh instead: fine for a pond, dear for a whole level.
- A `UvScroll` whose offset is zero (at rest) is drawn by the ordinary program.
- The texture should tile: its left edge must continue its right edge (and top continue
  bottom, if it moves that way).
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels. A 64-texel texture can repeat 30 times across one mesh;
  a 256-texel one, 7 times.

#### Guide and reference

- Guide: [Effects: Water and other moving textures](#water-and-other-moving-textures),
  [what a moving texture costs](#what-a-moving-texture-costs)
- Reference: [`UvScroll`](reference.md#uvscroll), [`Mesh3d`](reference.md#mesh3d)
- Related features: [Fog by distance](#fog-by-distance), [Materials](models.md#materials),
  [Blend modes: glow and shade](#blend-modes-glow-and-shade)

### Blend modes: glow and shade

#### What it is

Something see-through is normally mixed *over* what is behind it. That is wrong for
light: a flame does not cover the wall behind it, it adds its light to it. A `Blend`
says how a rectangle, a sprite or a mesh is mixed with what is already drawn: over it,
added to it (glows, fire, beams) or taken away from it (dark smoke, shade).

#### Turn it on

Put a [`Blend`](reference.md#blend) component beside a `Quad`, a `Sprite` or a
`Mesh3d`. From Blender, the object property `Blend` does it. An entity without the
component is drawn as always, and a game that uses neither `Add` nor `Subtract` sends
the graphics chip exactly what it sent before.

#### Smallest example

```rust
use bevy_ps2::{Blend, Color, Quad};

// A beam of light: its colour is added to whatever it crosses.
commands.spawn((
    Quad { size: Vec2::new(300.0, 6.0), color: Color(90, 60, 20) },
    Blend::Add,
    Transform::from_xyz(0.0, 40.0, 5.0),
));

// The light around a lamp, in 3D.
let mut halo = Mesh3d::new(ball, Color(120, 90, 30));
halo.unlit = true;
commands.spawn((halo, Blend::Add, Transform::from_xyz(2.0, 1.5, -3.0)));
```

#### Settings and defaults

| Setting | What the screen gets | For |
|---|---|---|
| `Blend::Over` (the default) | the thing over the background, by its alpha | glass, water, every ordinary sprite |
| `Blend::Add` | background + thing × alpha, stopping at white | glows, fire, sparks, beams, lamps |
| `Blend::Subtract` | background − thing × alpha, stopping at black | dark smoke, shade, ink |

The alpha is 1 for a `Quad` (make its colour darker for less), and the texture's alpha
times `opacity` for a `Sprite` or a `Mesh3d`. With `Add`, black adds nothing, so a
picture on a black background needs no alpha at all.

#### Blender properties

- [`Blend`](#the-blend-property): the text `add` or `subtract` on a mesh object gives
  its meshes this component. Give the material an Emission shader too, so it is unlit.

#### Example program

- [`mixes`](#the-mixes-example): all three modes on rectangles, sprites and meshes,
  each pixel checked against the graphics chip's blend formula.
- [`blends`](measuring.md#the-blends-example): grids of blended pixels to read back on a console:
  the measurement the formula still needs.
- [`embers`](particles.md#the-embers-example): particles, which are added to the picture.

#### Used in

Every example in which `Blend` or `AlphaMode` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](particles.md#the-embers-example) | `Blend` at `examples/embers/src/lib.rs` line 238; `AlphaMode` at line 238 |  |
| [`gallery`](examples/gallery.md) | `Blend` at `examples/gallery/src/lib.rs` line 262; `AlphaMode` at line 262 |  |
| [`mixes`](#the-mixes-example) | `Blend` at `examples/mixes/src/lib.rs` line 166; `AlphaMode` at line 246 |  |
| `surfaces` | `Blend` at `examples/surfaces/src/lib.rs` line 204 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. The arithmetic of
  `Add` and `Subtract` in the software model is from the chip's public documentation,
  not measured on a console: a glow can come out a step brighter or darker there.
- The mode is one register of the graphics chip, written only where the mode changes
  from one thing drawn to the next. For meshes the engine first waits for the vector
  unit to finish what is queued. None of this has been timed on a console.
- A mesh with `Add` or `Subtract` is see-through whatever its `alpha_mode`: drawn after
  the solid meshes, farthest first, hidden by solid things in front, hiding nothing.

#### Guide and reference

- Guide: [Effects: Glow: additive and subtractive blending](#glow-additive-and-subtractive-blending),
  [what is not confirmed](#what-is-not-confirmed),
  [From Blender to the PS2: Glows](#glows-the-blender-side)
- Reference: [`Blend`](reference.md#blend), [`AlphaMode`](reference.md#alphamode)
- Related features: [Particles](particles.md#particles-2), [Materials](models.md#materials),
  [Point lights](lighting.md#point-lights)

## The Blender properties and names of this chapter

### The `Blend` property

#### What it does

The object is added to what is behind it (a glow: a flame, a lamp's halo, a beam of
light) or taken away from it (shade, dark smoke), instead of covering it.

#### Where to put it in Blender

On a **mesh object**: Object tab → Custom Properties → New, then the gear: name it
`Blend`, set its type to **String**. Give the object's material an **Emission** shader
as well, so that it shows its own colour whatever the game's lights do.

#### Value and default

| | |
|---|---|
| Value | The text `add` or `subtract` (capitals do not matter) |
| Default | Not there, or any other value: the object is drawn as usual |

#### What it becomes in the game

The component [`Blend::Add`](reference.md#blend) or `Blend::Subtract` on every drawn
part of the object (each of its materials). See
[Blend modes: glow and shade](#blend-modes-glow-and-shade) and
[Materials](models.md#materials).

#### Example

In Blender, on the object `Lantern`:

```text
Blend = add
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((unlit(strip, FLOOR), Blend::Add, Transform::default()));
```

#### Shown by

No example shows this yet. [`mixes`](#the-mixes-example) puts `Blend::Add` and
`Blend::Subtract` on meshes, sprites and rectangles in code and checks the colours that
come out.

#### Used in

Every example in which `"Blend"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `surfaces` | `"Blend"` at `examples/surfaces/make-assets.py` line 156 |  |

#### Limits and messages

- Console status: built for the console, not run on one yet. The rule from Blender is
  checked by a unit test of the scene reader, not yet by an exported `.blend`.
- The value must be text: `Blend` = 1 does nothing.
- Black adds nothing, so a glow needs no alpha: paint it bright in the middle and black
  at the rim. The colour's alpha still scales how much is added.
- The object is see-through to the engine whatever its material says: drawn after the
  solid things, hidden by what is in front of it, and hiding nothing.
- Several materials on the object all glow: split the object if only a part should.
- Blender's viewport shows the object as an ordinary solid one.
- The converter prints nothing for it.
- The guides: [Glows](#glows-the-blender-side) and
  [Effects: from Blender](#3-from-blender).

### The `ScrollU` property

#### What it does

The object's texture slides **across** it, all the time: water, lava, a conveyor belt.
The mesh stays as it is.

#### Where to put it in Blender

On a **mesh object** whose material has a texture that tiles (Image Texture, extension
**Repeat**, which is Blender's default): Object tab → Custom Properties → New.

#### Value and default

| | |
|---|---|
| Value | A number: widths of the texture a second. 0.25 slides the picture a quarter of its width a second; negative goes the other way |
| Default | 0: the texture does not move across |

#### What it becomes in the game

The x of `speed` in a [`UvScroll`](reference.md#uvscroll) on each drawn part of the
object. [`ScrollV`](#the-scrollv-property) on the same object is the y of the same component. See
[Textures that move](#textures-that-move).

#### Example

In Blender, on the object `Pond`:

```text
ScrollU = 0.25
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((pond, UvScroll::new(Vec2::new(0.25, 0.1)), Transform::default()));
```

#### Shown by

No example shows this yet. [`mist`](#the-mist-example) puts a `UvScroll` on its pond in
code and checks that the texture moves.

#### Used in

Every example in which `"ScrollU"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `surfaces` | `"ScrollU"` at `examples/surfaces/make-assets.py` line 159 |  |

#### Limits and messages

- Console status: built for the console, not run on one yet. There a mesh with a moving
  texture is drawn by the main CPU in a game without fog.
- The value must be a number: text does nothing. With both `ScrollU` and `ScrollV` at
  0 the object gets no `UvScroll`.
- The texture's left edge must continue its right edge, or a seam slides across.
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels.
- The converter prints nothing for it: the property travels as a plain number.
- The guide:
  [Water and other moving textures](#water-and-other-moving-textures).

### The `ScrollV` property

#### What it does

The object's texture slides **down** it, all the time: a waterfall, rain on glass, a belt.
The mesh stays as it is.

#### Where to put it in Blender

On a **mesh object** whose material has a texture that tiles (Image Texture, extension
**Repeat**, which is Blender's default): Object tab → Custom Properties → New.

#### Value and default

| | |
|---|---|
| Value | A number: heights of the texture a second. 0.1 slides the picture a tenth of its height a second; negative goes the other way |
| Default | 0: the texture does not move down |

#### What it becomes in the game

The y of `speed` in a [`UvScroll`](reference.md#uvscroll) on each drawn part of the
object. [`ScrollU`](#the-scrollu-property) on the same object is the x of the same component. See
[Textures that move](#textures-that-move).

#### Example

In Blender, on the object `Waterfall`:

```text
ScrollV = 0.1
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((waterfall, UvScroll::new(Vec2::new(0.0, 0.1)), Transform::default()));
```

#### Shown by

No example shows this yet. [`mist`](#the-mist-example) puts a `UvScroll` on its pond in
code and checks that the texture moves.

#### Used in

Every example in which `"ScrollV"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `surfaces` | `"ScrollV"` at `examples/surfaces/make-assets.py` line 160 |  |

#### Limits and messages

- Console status: built for the console, not run on one yet. There a mesh with a moving
  texture is drawn by the main CPU in a game without fog.
- The value must be a number: text does nothing. With both `ScrollU` and `ScrollV` at
  0 the object gets no `UvScroll`.
- The texture's top edge must continue its bottom edge, or a seam slides down.
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels.
- The converter prints nothing for it: the property travels as a plain number.
- The guide:
  [Water and other moving textures](#water-and-other-moving-textures).

### The `NoFog` property

#### What it does

The game's fog leaves the object alone: it keeps its own colour at any distance. For a
beacon, a far light or a sign that must stay readable.

#### Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. A property on a collection, a mesh or a material is not carried over.

#### Value and default

| | |
|---|---|
| Value | Anything: the engine only looks at whether the property is there (`NoFog` = 0 is still on; remove the property to switch it off) |
| Default | Not there: the object is fogged like the rest |

#### What it becomes in the game

The component [`NoFog`](reference.md#nofog) on each drawn part of the object. It does
something only in a game that has a [`Fog`](reference.md#fog) resource
([Fog by distance](#fog-by-distance)).

#### Example

In Blender, on the object `Beacon`:

```text
NoFog = 1
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((beacon, NoFog, Transform::from_translation(BEACON)));
```

#### Shown by

No example shows this yet. [`mist`](#the-mist-example) puts the
`NoFog` component on a mesh in code and checks that it keeps its colour.

#### Used in

Every example in which `"NoFog"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `surfaces` | `"NoFog"` at `examples/surfaces/make-assets.py` line 161 |  |

#### Limits and messages

- The converter prints nothing for it: the property travels as a plain number or text.
- The exporter must have **Include → Custom Properties** on, or it does not arrive.

## The examples of this chapter

### The `mixes` example

#### What it shows

The three ways something can be mixed with what is behind it: over it, added to it, taken
away from it. Rectangles, sprites and meshes in each mode, every one checked against the
graphics chip's blend formula.

#### Picture

![The example mixes on screen](images/examples/mixes.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc mixes --run` |
| In a browser | `./x web mixes --run` |
| On a console | `./x ps2 mixes --release --run` |
| Its checks | `./x pc mixes --test`, `./x web mixes --test`, `./x ps2 mixes --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

41 checks in a run on a PC (`./x pc mixes --test`); the program prints each with `ok` or
`FAIL`:

- everything is there
- a rectangle is added to the strip
- two rectangles are added one after the other
- a rectangle is taken away from the strip
- a rectangle with Blend::Over is solid
- the strip itself is untouched between them
- a sprite as always
- a sprite, added
- a sprite, taken away
- a sprite, added at half strength
- a plain sprite drawn after those is as always
- a rectangle is added to the strip
- two rectangles are added one after the other
- a rectangle is taken away from the strip
- a rectangle with Blend::Over is solid
- the strip itself is untouched between them
- a sprite as always
- a sprite, added
- a sprite, taken away
- a sprite, added at half strength
- a plain sprite drawn after those is as always
- the first sprite after the 3D glows is mixed as always
- adding stops at full brightness
- taking away stops at black
- the wall
- a glow is added to the wall behind it
- a glow at half strength adds half
- shade is taken away from the wall
- a textured glow adds its picture
- less where the picture is half see-through
- up to white and no further
- and nothing where the picture is empty
- ordinary glass drawn after the glows is mixed as always
- a solid block in front of a glow hides it
- a glow behind the wall does not show
- a glow over the background
- two glows that cross both show: a glow does not write depth
- a glow cut at the edge of the view (on the CPU) is added too
- the strip of floor was cut on the CPU, the rest went to the vector unit
- the picture is the software model's reference
- the next frames are the same picture: nothing is left switched over

The source has 10 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 152 |
| [Sprites](2d.md#sprites) | `Sprite` at `src/lib.rs` line 191 |
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 209 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 81 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 319 |
| [Blend modes: glow and shade](#blend-modes-glow-and-shade) | `Blend` at `src/lib.rs` line 166; `AlphaMode` at line 246 |
| [Baked light](lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 112 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 110; `Camera3d` at line 215 |
| [Materials](models.md#materials) | `AlphaMode` at `src/lib.rs` line 246; `.textured` at line 241; `.unlit` at line 112 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 74 |
- **Engine types:** [`AlphaMode`](reference.md#alphamode),
  [`Blend`](reference.md#blend), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`MeshId`](reference.md#meshid), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Quad`](reference.md#quad),
  [`Sprite`](reference.md#sprite), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/mixes/src/lib.rs`.

#### See also

- Guide: [Glow: additive and subtractive
  blending](#glow-additive-and-subtractive-blending)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `mist` example

#### What it shows

Fog by distance and a moving texture: posts receding into mist that joins the sky's
horizon, a beacon the fog leaves alone, and a pond whose texture slides.

#### Picture

![The example mist on screen](images/examples/mist.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc mist --run` |
| In a browser | `./x web mist --run` |
| On a console | `./x ps2 mist --release --run` |
| Its checks | `./x pc mist --test`, `./x web mist --test`, `./x ps2 mist --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 206 |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 497 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 110 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 277 |
| [Fog by distance](#fog-by-distance) | `Fog` at `src/lib.rs` line 233; `NoFog` at line 166 |
| [Textures that move](#textures-that-move) | `UvScroll` at `src/lib.rs` line 200 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 281 |
| [Baked light](lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 144 |
| [Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 114 |
| [Blob shadows](lighting.md#blob-shadows) | `BlobShadow` at `src/lib.rs` line 155 |
| [A sky](lighting.md#a-sky) | `Sky` at `src/lib.rs` line 112 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 143; `Camera3d` at line 124 |
| [Materials](models.md#materials) | `.textured` at `src/lib.rs` line 193; `.unlit` at line 144 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 85 |
- **Engine types:** [`Ambient`](reference.md#ambient),
  [`BlobShadow`](reference.md#blobshadow), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`Fog`](reference.md#fog),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`NoFog`](reference.md#nofog), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Sky`](reference.md#sky), [`Text`](reference.md#text),
  [`UvScroll`](reference.md#uvscroll). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/mist/src/lib.rs`.

#### See also

- Guide: [Fog](#fog)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `fog` example

#### What it shows

Fog by distance over a world-sized view: nine blocks out to 100 metres in a fog from 45 to
95 metres, then a thick one from 10 to 40 in another colour, then none, then under
coloured lights. Each block's colour is checked against the graphics chip's mix.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc fog --run` |
| In a browser | `./x web fog --run` |
| On a console | `./x ps2 fog --release --run` |
| Its checks | `./x pc fog --test`, `./x web fog --test`, `./x ps2 fog --release --test` |

#### Controls

Nothing to steer: the show plays by itself.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 131 |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 329 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 78 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 259 |
| [Fog by distance](#fog-by-distance) | `Fog` at `src/lib.rs` line 136 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 260 |
| [Baked light](lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 116 |
| [Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 148 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 115; `Camera3d` at line 95 |
| [Materials](models.md#materials) | `.unlit` at `src/lib.rs` line 116 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 70 |
- **Engine types:** [`Ambient`](reference.md#ambient),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`Fog`](reference.md#fog), [`FrameStats`](reference.md#framestats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet; the checksum it prints is the software model's.

#### Files

`examples/fog/src/lib.rs`.

#### See also

- Guide: [Fog](effects.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
