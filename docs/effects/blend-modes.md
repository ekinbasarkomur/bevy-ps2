# Blend modes: glow and shade

Something see-through is normally mixed *over* what is behind it: half-clear red glass
in front of a white wall gives pink. That is wrong for light. A flame does not cover
the wall behind it, it adds its light to it. A [`Blend`](../reference.md#blend) says how a
rectangle, a sprite or a mesh is mixed with what is already drawn:

| `Blend` | What the screen gets | For |
|---|---|---|
| `Over` (the default) | the thing over the background, by its alpha | glass, water, smoke, every ordinary sprite |
| `Add` | background + thing × alpha, stopping at white | glows, fire, sparks, beams, lamps, magic |
| `Subtract` | background − thing × alpha, stopping at black | dark smoke, shade, ink, a vignette |

(**Alpha** is how solid a pixel is, from clear to solid.) With `Add`, black adds
nothing, so a picture on a black background needs no alpha at all: the black simply is
not there. With `Subtract`, black takes nothing away.

![Two strips with coloured squares and striped sprites on top; below, a brown wall with five panels, and glowing shapes to its right](../images/examples/mixes.png)
*`examples/mixes`: every mode on rectangles and sprites (the two strips at the top) and
on meshes (the panels on the wall below).*

> **Passed on a console** on 27 December 2026: all 40 checks of `examples/mixes`, and its picture
> is the PC's, pixel for pixel (0xc2849311). On a PC and in a browser these two modes are
> drawn by the software model of the graphics chip with arithmetic taken **from the chip's
> public documentation**. The program that measures it over many values, `examples/blends`,
> has not run on a console (see [What is not confirmed](#what-is-not-confirmed)): a glow
> with other values could still come out a step brighter or darker there than on a PC.

## A glowing rectangle or sprite

Put a `Blend` on the entity, next to its [`Quad`](../2d.md#rectangles) (a rectangle of one
colour) or [`Sprite`](../2d.md#sprites) (a picture). Nothing else changes. `mixes` lays
squares on a strip of a known colour:

From `examples/mixes/src/lib.rs`, lines 158-168:

```rust
        let square = |color: Color| Quad {
            size: Vec2::splat(40.0),
            color,
        };
        // A rectangle added, two added on top of each other, one taken away, and one
        // that says `Blend::Over`, which is a plain solid rectangle.
        commands.spawn((
            square(WARM),
            Blend::Add,
            Transform::from_xyz(-260.0, y, 1.0),
        ));
```

From `examples/mixes/src/lib.rs`, lines 179-183:

```rust
        commands.spawn((
            square(INK),
            Blend::Subtract,
            Transform::from_xyz(-140.0, y, 1.0),
        ));
```

- `square(WARM)` is a 40 by 40 pixel `Quad` in the colour `WARM`, (100, 50, 25).
- `Blend::Add` beside it: the square is not painted over the strip, its colour is added
  to the strip's. On the dark strip (40, 60, 80) the screen shows (140, 110, 105).
- The third number of `from_xyz` is the layer. The strip is at 0.0 and the square at
  1.0: a higher number is drawn later, and a glow can only light what was drawn before
  it.

And the same on sprites, with one more knob, `opacity`:

From `examples/mixes/src/lib.rs`, lines 191-200:

```rust
        let sprite = Sprite::new(picture, Vec2::new(64.0, 32.0));
        let faint = Sprite {
            opacity: 128,
            ..sprite
        };
        commands.spawn((sprite, Blend::Over, Transform::from_xyz(-10.0, y, 1.0)));
        commands.spawn((sprite, Blend::Add, Transform::from_xyz(60.0, y, 1.0)));
        commands.spawn((sprite, Blend::Subtract, Transform::from_xyz(130.0, y, 1.0)));
        commands.spawn((faint, Blend::Add, Transform::from_xyz(200.0, y, 1.0)));
        commands.spawn((sprite, Transform::from_xyz(268.0, y, 2.0)));
```

The rules:

- A `Quad` adds (or takes away) its `color` in full. To make it fainter, make the
  colour darker: half the numbers is half the glow.
- A `Sprite` adds its texels times its `tint`, by the texture's alpha times its
  `opacity` (255 is all of it; `faint` above adds half). Fade a glow out by lowering
  `opacity`.
- The layer rule is the one for all 2D: a higher `translation.z` is drawn later. A glow
  lights what was drawn before it, so give it a higher `z` than what it should light.
  Among glows the order does not matter: adding gives the same sum either way.
- Several glows on one spot add up, and each channel stops at full brightness. Keep
  the colours of things that overlap a lot dark (sparks: 40 to 80 a channel), or the
  middle burns out to white, which is sometimes exactly what is wanted.
- `Blend::Over` is the same as no `Blend` at all.

## A glowing mesh

The same component beside a [`Mesh3d`](../reference.md#mesh3d). `mixes` first makes itself
a helper for meshes that ignore the light, then spawns panels in front of a wall:

From `examples/mixes/src/lib.rs`, lines 109-114:

```rust
/// A mesh shown in exactly its own colour: no light on it.
fn unlit(mesh: MeshId, color: Color) -> Mesh3d {
    let mut part = Mesh3d::new(mesh, color);
    part.unlit = true;
    part
}
```

From `examples/mixes/src/lib.rs`, lines 226-248:

```rust
    let tile = meshes.add(panel(0.8, 1.0));
    commands.spawn((
        unlit(tile, GLOW),
        Blend::Add,
        Transform::from_translation(GLOW_AT),
    ));
    let mut faint = unlit(tile, GLOW);
    faint.opacity = 128;
    commands.spawn((faint, Blend::Add, Transform::from_translation(FAINT_AT)));
    commands.spawn((
        unlit(tile, SHADE),
        Blend::Subtract,
        Transform::from_translation(SHADE_AT),
    ));
    commands.spawn((
        unlit(tile, Color(255, 255, 255)).textured(picture),
        Blend::Add,
        Transform::from_translation(PICTURE_AT),
    ));
    let mut glass = unlit(tile, GLASS);
    glass.alpha_mode = AlphaMode::Blend;
    glass.opacity = 128;
    commands.spawn((glass, Transform::from_translation(GLASS_AT)));
```

Five panels of one mesh (`tile`): a glow, the same glow at half strength
(`opacity = 128`), a patch of shade, a glow with a picture on it, and, for comparison, a
pane of ordinary glass (no `Blend`; `AlphaMode::Blend` is what makes a mesh see-through
in the ordinary way). What the screen shows on the wall, whose colour is (60, 40, 20):

| Panel | Its colour | On screen | Why |
|---|---|---|---|
| glow, `Blend::Add` | (100, 80, 200) | (160, 120, 220) | wall + colour |
| the same, `opacity = 128` | (100, 80, 200) | (110, 80, 120) | wall + half the colour |
| shade, `Blend::Subtract` | (30, 10, 50) | (30, 30, 0) | wall − colour; blue would be −30 and stops at 0 |
| glass, no `Blend`, `opacity = 128` | (220, 220, 255) | (140, 130, 137) | half-way from the wall to the glass |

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

From Blender, a mesh object gets its `Blend` from a custom property of that name:
[the `Blend` property](#the-blend-property).

## The formula

The graphics chip mixes a pixel by one formula, per colour channel:

```text
((A - B) * C >> 7) + D
```

A, B and D are each the source colour (what is being drawn), the destination colour
(what is on screen already) or zero; C is an alpha, where 0x80 (128) means 1.0; `>> 7`
divides by 128, rounding down. Ordinary transparency is `(source − destination) × alpha
+ destination`. `Add` is `(source − 0) × alpha + destination` and `Subtract` is
`(0 − source) × alpha + destination`. `mixes` has the three as a function, and compares
every pixel it reads with it:

From `examples/mixes/src/lib.rs`, lines 301-315:

```rust
fn mixed(blend: Blend, source: Rgb, alpha: i32, under: Rgb) -> Rgb {
    let channel = |s: i32, d: i32| {
        let product = match blend {
            Blend::Over => s - d,
            Blend::Add => s,
            Blend::Subtract => -s,
        } * alpha;
        ((product >> 7) + d).clamp(0, 255)
    };
    (
        channel(source.0, under.0),
        channel(source.1, under.1),
        channel(source.2, under.2),
    )
}
```

`channel` is the formula for one of red, green and blue: `s` is the source, `d` what is
under it; `.clamp(0, 255)` is the stopping at black and at white. For the glass in the
table above: red is ((220 − 60) × 64 >> 7) + 60 = 140 (an `opacity` of 128 is an alpha
of 64 here, a half).

## What is not confirmed

The software model's version of ordinary transparency was measured on a console. For
`Add` and `Subtract` the model follows the public documentation of the chip:

| | The model does | Known from |
|---|---|---|
| The formula and which input each setting chooses | as above | documentation |
| Rounding of the product | shifted down 7 bits, towards minus infinity | measured for `Over`; assumed the same for the others |
| A result above 255 or below 0 | stops at 255 or 0 (the engine always sets "clamp") | documentation |
| The alpha left in the picture | the source's | measured for `Over` |

[`examples/blends`](../measuring/pictures.md#the-blends-example) is the measurement: 14 grids of 512
blended cells each (every combination of eight source values, eight alphas and eight
destination values, with and without a texture, with the alpha coming from the texture
and from the corner), each read back and compared with the formula. On a PC it compares
the model with itself and passes. Run on a console it lists every pixel that differs.
Until then:

- pictures with `Add` and `Subtract` are the model's, and `mixes` prints its checksum
  as such;
- a game that uses neither is not affected in any way.

## Settings and defaults

| Setting | What the screen gets | For |
|---|---|---|
| `Blend::Over` (the default; the same as no `Blend`) | the thing over the background, by its alpha | glass, water, every ordinary sprite |
| `Blend::Add` | background + thing × alpha, stopping at white | glows, fire, sparks, beams, lamps |
| `Blend::Subtract` | background − thing × alpha, stopping at black | dark smoke, shade, ink |

| What is drawn | Its alpha | To make the glow fainter |
|---|---|---|
| `Quad` | always 1 | make its `color` darker |
| `Sprite` | the texture's alpha × `opacity` | lower `opacity` (255 is full) |
| `Mesh3d` | the texture's alpha × `opacity` | lower `opacity` (255 is full) |

## Try changing

Edits to `examples/mixes/src/lib.rs`. `./x pc mixes --run` to look,
`./x pc mixes --test` for the checks, `git checkout examples/mixes` to put it back. Any
change to the picture also fails the check "the picture is the software model's
reference", which compares a checksum of the whole screen.

| Change | What you see | What the checks report |
|---|---|---|
| Take `Blend::Add` off the first panel (`unlit(tile, GLOW)` with `GLOW_AT`) | The glow is a solid lilac panel, (100, 80, 200), that covers the wall instead of lighting it to (160, 120, 220) | "everything is there" (25 entities with a `Blend`, not 26) and "a glow is added to the wall behind it" fail |
| Full strength: `faint.opacity = 128;` becomes `255` | The second panel is as bright as a full glow, (160, 120, 220) instead of (110, 80, 120) | "a glow at half strength adds half" fails |
| Draw the glow before the strip: the first square's `Transform::from_xyz(-260.0, y, 1.0)` becomes `(-260.0, y, -1.0)` | The square is gone from both strips: the strip, drawn later, covers it | "a rectangle is added to the strip" fails on both strips, and "adding stops at full brightness" fails |
| A glow so bright it burns out: `const GLOW: Color = Color(100, 80, 200);` becomes `Color(250, 250, 250)` | The glowing panels are white | Only "the picture is the software model's reference" fails: the other checks work their colours out from the same constant |
| Bring the hidden glow in front of the wall: `HIDDEN_AT`'s last number `-1.0` becomes `0.5` | A small glowing square appears on the wall, (160, 120, 220) | "a glow behind the wall does not show" fails |

![The mixes example as it is](../images/examples/mixes.png)
![The same with the first three changes: the first square is missing from both strips, the first panel is a solid lilac with the green block on it, the second panel is as bright as a full glow](../images/effects/mixes-changed.png)
*`mixes` as it is (above) and with the first three rows applied at once (below).*

The same three modes on a level's objects, switched from the asset script instead of
the code, are under [the `Blend` property](#try-changing-1).

## Common mistakes

- **The glow does not show**: it is drawn before what it should light. In 2D give it a
  higher `z`; in 3D this cannot happen (glows are drawn after the solid meshes), but a
  solid thing in front of it hides it, as it should.
- **The glow is a solid coloured box**: the entity has no `Blend`, or (from Blender) the
  property's value is not the text `add`.
- **The glow has a dark square around it**: with `Blend::Over` the black background of
  a glow picture covers what is behind it. With `Blend::Add` black adds nothing.
- **Everything burns out to white**: many bright glows on one spot. Use darker colours
  or a lower `opacity`.
- **A glowing mesh is dull or changes with the lights**: it is lit. Set `unlit` (from
  Blender: an Emission shader).
- **Shade does nothing on a dark floor**: taking away stops at black; there was nothing
  left to take.
- **Only the front of a closed shape glows**: back faces are not drawn unless
  `double_sided` is set, and with it front and back both add.

## Used in

Every example in which `Blend` or `AlphaMode` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](../particles/examples.md#the-embers-example) | `Blend` at `examples/embers/src/lib.rs` line 238; `AlphaMode` at line 238 | A pane of ordinary glass (`AlphaMode::Blend`) in front of particles, which are added by default; one emitter is given `Blend::Over` to be mixed the ordinary way |
| [`gallery`](../examples/gallery.md) | `Blend` at `examples/gallery/src/lib.rs` line 262; `AlphaMode` at line 262 | Not the component: checks that the prop `Glass` arrived from Blender with `AlphaMode::Blend` and the fern with `AlphaMode::Cutout` |
| [`mixes`](#the-mixes-example) | `Blend` at `examples/mixes/src/lib.rs` line 166; `AlphaMode` at line 246 | All three modes on rectangles, sprites and meshes, each pixel compared with the formula |
| [`surfaces`](../effects.md#the-surfaces-example) | `Blend` at `examples/surfaces/src/lib.rs` line 204 | Reads the `Blend` the loader put on the panes from Blender's property, and compares their pixels with the formula |

## What it costs

Console status: **passed on a console**, in `mixes` and `embers` (27 December 2026). None of
the costs below has been timed on a console.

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

An entity without the component is drawn as always, and a game that uses neither `Add`
nor `Subtract` sends the graphics chip exactly what it sent before.

## The `Blend` property

### What it does

The object is added to what is behind it (a glow: a flame, a lamp's halo, a beam of
light) or taken away from it (shade, dark smoke), instead of covering it. Blender has no
material setting that says so and survives the export, which is why it is a custom
property.

### Where to put it in Blender

On a **mesh object**: Object tab → Custom Properties → New, then the gear: name it
`Blend`, set its type to **String** and its value to `add` or `subtract`. (The panel is
pictured under [the `NoFog` property](fog.md#where-to-put-it-in-blender).) Two things go with
it:

- Give the object's material an **Emission** shader as well
  ([Baked light](../lighting.md#baked-light)), so that it
  shows its own colour whatever the game's lights do.
- Black adds nothing, so a glow needs no alpha: paint or texture it bright in the
  middle and black at the rim. Its base colour's alpha (or the texture's) still scales
  how much is added.

Blender's viewport shows such an object as an ordinary solid one: what it will look
like is seen in the game (`./x pc <game> --run`).

### Value and default

| | |
|---|---|
| Value | The text `add` or `subtract` (capitals do not matter: `ADD` and `Add` work too) |
| Default | Not there, any other text, or a number: the object is drawn as usual |

### What it becomes in the game

The component [`Blend::Add`](../reference.md#blend) or `Blend::Subtract` on every drawn
part of the object (each of its materials is one drawn part: all of them glow; split
the object if only a part should). The object is then see-through to the engine whatever
the material's render method says: drawn after the solid things, hidden by what is in
front of it, and hiding nothing. See
[Blend modes: glow and shade](#blend-modes-glow-and-shade) and
[Materials](../models/materials.md#materials).

### Example

In `examples/surfaces`, three panes hang in front of a wall in
`assets/levels/LVL_Surfaces.glb`. The object `Glow` has

```text
Blend = add
```

the object `Shade` has `Blend = subtract`, and `Plain` has no such property. The script
that writes the level sets them in these lines:

From `examples/surfaces/make-assets.py`, lines 35-158:

```python
BLEND_OF_GLOW = "add"
BLEND_OF_SHADE = "subtract"
# ...
    ("Glow", "Glow", (-3.7, 2.0, -7.0), {"Blend": BLEND_OF_GLOW}),
    ("Shade", "Shade", (-2.5, 2.0, -7.0), {"Blend": BLEND_OF_SHADE}),
    ("Plain", "Plain", (-1.3, 2.0, -7.0), {}),
```

In the game `Glow` (two materials, both added to the wall) is brighter than the wall,
`Shade` is darker and `Plain` covers it: the pictures are under
[Try changing](#try-changing-1) below.

### The same from code

For a mesh spawned in code, put the component beside the `Mesh3d`:

From `examples/mixes/src/lib.rs`, lines 227-231:

```rust
    commands.spawn((
        unlit(tile, GLOW),
        Blend::Add,
        Transform::from_translation(GLOW_AT),
    ));
```

### What the converter and the loader do

1. **Export**: Blender writes the property into the object's glTF `extras`:
   `"extras": {"Blend": "add"}`.
2. **Build**: `properties_of` in `tools/gltf2scene.py` writes it into the scene file as
   the name and a text. It does not look at the name and prints nothing for it. (The
   Emission shader is handled separately, by the converter's material code: it makes the
   material a baked one, which arrives as `unlit`.)
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads it back as
   `Value::Text("add")`.
4. **Spawn**: `Scenes::spawn_under` calls `blend_of` (same file) for every object. It
   looks for a property named `Blend` whose value is **text** equal to `add` or
   `subtract`, capitals ignored, and gives `Blend::Add` or `Blend::Subtract`; anything
   else gives nothing. The component is inserted on every entity that draws a part of
   the object.

### Try changing

Edits to `examples/surfaces/make-assets.py`; run the script, then
`./x pc surfaces --run`. The labels under the panes (`ADD`, `SUBTRACT`, `PLAIN`) are
made from the components the objects really got.

| Change | What you see | What the checks report |
|---|---|---|
| No mode: `BLEND_OF_GLOW = "none"` and `BLEND_OF_SHADE = "none"` (any text that is neither word) | Both panes cover the wall with their own dark colours, (60, 50, 120), (90, 30, 10) and (50, 40, 30); all three labels read `PLAIN` (second picture) | 15 passed, 6 failed: "Blend = add: both drawn parts of Glow (one a material) carry Blend::Add", "Blend = subtract: Shade carries Blend::Subtract", "objects without the properties got none of the components", "the left half of Glow is the wall plus its colour", "the right half of Glow is the wall plus its other colour", "Shade is the wall minus its colour" |
| Swapped, one in capitals: `BLEND_OF_GLOW = "subtract"`, `BLEND_OF_SHADE = "ADD"` | `Glow` darkens the wall, to (60, 40, 0) and (30, 60, 50); `Shade` brightens it to (170, 130, 90). The labels read `SUBTRACT` and `ADD`: capitals do not matter (third picture) | 16 passed, 5 failed: the two "Blend = ..." checks and the three about the panes' pixels |
| A number instead of text: `BLEND_OF_GLOW = 1` | No `Blend` arrives: the pane covers the wall with (60, 50, 120) and (90, 30, 10) | "Blend = add: both drawn parts of Glow (one a material) carry Blend::Add", "objects without the properties got none of the components" and the two checks of Glow's halves fail |
| Missing | The object covers what is behind it, like `Plain` | "Plain, with no Blend, covers the wall with its own colour" passes as the example is |
| Another spelling of the name (`blend`) on `Glow` | No `Blend` arrives: the name is compared exactly, only the value's capitals are ignored | The same 4 fail as with a number; 17 pass |
| On an object that draws nothing (an empty, a light) | Nothing | Follows from `Scenes::spawn_under` in the same file: the component goes on the entities that draw the object's parts |
| Together with `NoFog`, on the far post: `{"NoFog": NO_FOG_OF_BEACON, "Blend": "add"}` | The post is added to the mist behind it and is almost white, (255, 255, 230), with and without fog | "without fog Beacon and Twin both show the post's own colour" fails |

![The three panes as they are: ADD in two brighter halves, SUBTRACT darker than the wall, PLAIN pale grey](../images/effects/surfaces.png)
![Without the two properties: three solid panes, all labelled PLAIN](../images/effects/surfaces-no-blend.png)
![Swapped: the first pane is dark and labelled SUBTRACT, the second bright and labelled ADD](../images/effects/surfaces-swapped.png)
*The panes on the wall: `add` and `subtract` as the example has them; with neither;
swapped.*

### Common mistakes

- **The object covers what is behind it**: the property's type is not String (a number
  does nothing), its value is misspelled (`additive`, `glow`), its name is not exactly
  `Blend`, or the exporter's **Include → Custom Properties** is off.
- **Only a part should glow, but the whole object does**: all materials of the object
  get the mode. Split the object.
- **The glow is shaded by the game's lights**: its material is not an Emission shader.
- **It looks solid in Blender**: it always does; look in the game.

### Used in

Every example in which `"Blend"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`surfaces`](../effects.md#the-surfaces-example) | `"Blend"` at `examples/surfaces/make-assets.py` line 156 | `add` on the pane `Glow` and `subtract` on the pane `Shade`, in front of a wall |

[`mixes`](#the-mixes-example) puts `Blend::Add` and `Blend::Subtract` on meshes, sprites
and rectangles in code and checks the colours that come out.

### Limits and messages

- Console status: built for the console, not run on one yet. The rule is checked by a
  unit test of the scene reader and by `examples/surfaces`, whose level is written by a
  script the way Blender's exporter writes it; not yet by a file exported from Blender
  itself.
- The value must be text: `Blend` = 1 does nothing.
- There is no `over` to write: leave the property out.
- The converter prints nothing for it.

## The `mixes` example

### What it shows

The three ways something can be mixed with what is behind it: over it, added to it, taken
away from it. Rectangles, sprites and meshes in each mode, every one checked against the
graphics chip's blend formula.

![Two strips with coloured squares and striped sprites on top; below, a brown wall with five panels, a green block, and red and blue glows to the right](../images/examples/mixes.png)
*Top: a dark and a bright strip, each with a square added, two added on top of each
other, one taken away, one solid, and five sprites. Below: the wall with its five
panels, a green block in front of the first glow, two glows that cross (red and blue),
and a glowing strip of floor.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc mixes --run` |
| In a browser | `./x web mixes --run` |
| On a console | `./x ps2 mixes --release --run` |
| Its checks | `./x pc mixes --test`, `./x web mixes --test`, `./x ps2 mixes --release --test` |

### Controls

None: it runs by itself, and it is a still picture. No button of the controller is
read, so no key of the PC does anything either.

### Its assets

None: everything is made in code. The sprite's picture is 8 by 8 texels in four bands
(solid orange, half see-through orange, white, and nothing at all), built by the
function `bands` and loaded with `display.load_texture`.

### A tour of the source

`examples/mixes/src/lib.rs`, in reading order.

**1. The `App`:** no `Update` system at all. Everything is spawned once and stays.

From `examples/mixes/src/lib.rs`, lines 80-86:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
```

**2. The colours** are constants at the top, so that the checks can work out what each
pixel must be.

**3. `setup`, the 2D part:** a loop over two strips, a dark and a bright one. On each:
the squares and sprites quoted in
[A glowing rectangle or sprite](#a-glowing-rectangle-or-sprite). The two strips are
there because adding only stops at white on a bright background, and taking away only
stops at black on a dark one. The sprite's picture:

From `examples/mixes/src/lib.rs`, lines 132-142:

```rust
/// The sprite's picture, 8 by 8: four bands of two columns each.
fn bands() -> [u32; 64] {
    let orange = ORANGE.pixel() & 0xFF_FFFF;
    let band = [
        orange | 0x80 << 24,
        orange | (HALF as u32) << 24,
        0x80FF_FFFF,
        0x00FF_FFFF,
    ];
    core::array::from_fn(|i| band[i % 8 / 2])
}
```

The top byte of each number is the texel's alpha: 0x80 is solid, `HALF` (0x40) is half,
0 is nothing. So one sprite shows, side by side, what a mode does with a solid, a half
clear, a white and an empty texel.

**4. `setup`, the 3D part:** a camera 8 metres in front of a wall, the five panels
quoted in [A glowing mesh](#a-glowing-mesh), and four more cases that test the rules for
see-through meshes:

From `examples/mixes/src/lib.rs`, lines 249-271:

```rust
    // A solid block in front of the first glow hides it; a glow behind the wall is hidden.
    let small = meshes.add(panel(0.3, 0.3));
    commands.spawn((unlit(small, BLOCK), Transform::from_translation(BLOCK_AT)));
    commands.spawn((
        unlit(small, GLOW),
        Blend::Add,
        Transform::from_translation(HIDDEN_AT),
    ));
    // Two glows that cross: the tilted one's middle is farther from the camera, so it
    // is drawn first, but its left end is in front of the flat one. Both must show
    // there: a glow leaves the depth buffer alone.
    let flat = meshes.add(panel(1.0, 1.0));
    commands.spawn((
        unlit(flat, RED),
        Blend::Add,
        Transform::from_translation(FLAT_AT),
    ));
    let wide = meshes.add(panel(4.0, 1.0));
    commands.spawn((
        unlit(wide, BLUE),
        Blend::Add,
        Transform::from_translation(TILTED_AT).with_rotation(Quat::from_rotation_y(0.349)),
    ));
```

The last mesh is a glowing strip of floor that runs past the camera: its triangles cross
the edge of the view, so on a console the main CPU cuts them instead of the vector unit,
and that path must add too.

**5. What plays by itself:** nothing moves. The picture is the same every frame, which
is itself one of the checks.

**6. `checks`** (in `First`) looks at frame 10 and at frame 12. At frame 10 it reads
pixels and compares each with `mixed`, the formula quoted in
[The formula](#the-formula). One comparison in full:

From `examples/mixes/src/lib.rs`, lines 486-490:

```rust
    same(
        "a glow at half strength adds half",
        FAINT_AT,
        mixed(Blend::Add, rgb(GLOW), 64, wall),
    );
```

`same(name, where, colour)` reads the pixel at a place of the 3D world and checks that
it is exactly that colour. At frame 12 it only compares the picture's checksum with the
one of frame 10.

### What it checks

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

What they prove:

- **Everything is there**: 12 rectangles and 11 sprites were drawn and 26 entities carry
  a `Blend`; nothing was dropped.
- **The ten that come twice** (once on the dark strip, once on the bright one): each
  mode gives exactly the formula's colour on rectangles and on every band of a sprite;
  two glows on one spot add up; `Blend::Over` is a plain rectangle; the strip between
  the squares is untouched; and a plain sprite drawn *after* blended ones is mixed the
  ordinary way, so the mode is put back.
- **Adding stops at full brightness, taking away stops at black**: on the bright strip
  red would be 300 and is 255; on the dark strip green would be −10 and is 0.
- **The wall and the eight after it**: the same for meshes, with `opacity`, with a
  texture's alpha, and next to ordinary glass.
- **A solid block hides a glow; a glow behind the wall does not show**: glows are
  tested against depth.
- **Two glows that cross both show**: glows do not write depth.
- **Cut at the edge of the view**: the main CPU's path adds as well, and exactly one
  mesh took that path while the other ten went to the vector unit.
- **The first sprite after the 3D glows**: the mode is put back between 3D and 2D too.
- **The picture is the model's reference, and the next frames are the same**: a PC and
  a browser draw the same picture, bit for bit, and nothing is left switched over from
  one frame to the next.

### Ideas to change

Edits to `examples/mixes/src/lib.rs`; `git checkout examples/mixes` puts it back. More
are under [Try changing](#try-changing) above.

| Change | What happens |
|---|---|
| The solid square taken away instead: in the spawn with `square(SOLID)`, `Blend::Over` becomes `Blend::Subtract` | The yellow square turns into a dark blue hole in the strip: (0, 0, 70) on the dark strip, (0, 0, 80) on the bright one. "a rectangle with Blend::Over is solid" fails on both strips |
| Glass that is not see-through: delete `glass.alpha_mode = AlphaMode::Blend;` | The fifth panel is solid, (220, 220, 255), although its `opacity` is still 128: `opacity` alone does nothing. "ordinary glass drawn after the glows is mixed as always" fails |
| The faint sprite at full strength: `opacity: 128,` becomes `opacity: 255,` | The fourth sprite on each strip is as bright as the second. "a sprite, added at half strength" fails on both strips |
| A glow that burns out: `const GLOW: Color = Color(100, 80, 200);` becomes `Color(250, 250, 250)` | The glowing panels are white. Only "the picture is the software model's reference" fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 152 |
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 191 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 209 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 81 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 319 |
| [Blend modes: glow and shade](blend-modes.md) | `Blend` at `src/lib.rs` line 166; `AlphaMode` at line 246 |
| [Baked light](../lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 112 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 110; `Camera3d` at line 215 |
| [Materials](../models/materials.md) | `AlphaMode` at `src/lib.rs` line 246; `.textured` at line 241; `.unlit` at line 112 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 74 |
- **Engine types:** [`AlphaMode`](../reference.md#alphamode),
  [`Blend`](../reference.md#blend), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`MeshId`](../reference.md#meshid), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 40 of 40 checks. Its picture was the software model's
(0xc2849311). The check does not hold a console to it until
[`blends`](../measuring/pictures.md#the-blends-example) has measured the arithmetic there.

### Files

`examples/mixes/src/lib.rs` is the whole program; `examples/mixes/src/main.rs` starts it.

### See also

- [`blends`](../measuring/pictures.md#the-blends-example): grids of blended pixels to read back on a
  console: the measurement the formula still needs.
- [`embers`](../particles/examples.md#the-embers-example): particles, which are added to the picture.
- [`surfaces`](../effects.md#the-surfaces-example): the same modes set from Blender.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
