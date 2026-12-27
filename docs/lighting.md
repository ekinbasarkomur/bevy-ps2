# Light, shadows and sky

How to make a game look lit. A PlayStation 2 cannot work out real shadows and bounced
light for a whole level sixty times a second, and it does not have to. The light of a
level never changes, so it is worked out once, in Blender, and stored in the level
itself: that is **baked light**. The few things that move (the player, a ball, a door)
get a handful of **coloured lights** while the game runs, a soft **blob shadow** on the
floor under them, and a **sky** behind it all. Together these four cost very little and
give a picture with a mood.

![A walled yard at dusk: an orange sky, grey-blue paving with a warm pool of light under a lamp, a white ball on a stand that is orange on one side and blue on the other, a ramp up to a platform](images/examples/dusk.png)
*The `dusk` example uses all four: the yard and its lamp light are baked, the white ball
on the stand takes its orange and blue from two coloured suns, the small ball that
circles the yard has a blob shadow, and the sky glows at the horizon.*

Each part is independent: add the ones you want. A game that adds none of this keeps
what it had: one white [`Light`](reference.md#light) and the
[`ClearColor`](reference.md#clearcolor) as background.

**In this chapter**

| Part | You want | You add | Its example |
|---|---|---|---|
| [Baked light](#baked-light) | A level lit the way you painted it | Emission materials in Blender; nothing in code | [`dusk`](lighting/examples.md#the-dusk-example) |
| [Coloured lights for what moves](#coloured-lights-for-what-moves) | Coloured light on moving things | `Ambient` (a resource) and up to three `Sun`s | [`dusk`](lighting/examples.md#the-dusk-example) |
| [Point lights](#point-lights) | A lantern or torch that lights what is near it | `PointLight` (a component) | [`lantern`](lighting/examples.md#the-lantern-example) |
| [Blob shadows](lighting/shadows-and-sky.md#blob-shadows) | Things that sit on the floor | `BlobShadow` (a component); `.fitted()` for stairs and ledges | [`dusk`](lighting/examples.md#the-dusk-example), [`lantern`](lighting/examples.md#the-lantern-example) |
| [A sky](lighting/shadows-and-sky.md#a-sky) | A sky, and hills or a skyline on it | `Sky` and `SkyPicture` (resources) | [`dusk`](lighting/examples.md#the-dusk-example), [`lantern`](lighting/examples.md#the-lantern-example) |

Then the two examples are walked through from their first line to their last:
[`dusk`](lighting/examples.md#the-dusk-example) and [`lantern`](lighting/examples.md#the-lantern-example). The chapter ends with
[how to check light in a game's own checks](lighting/examples.md#checking-the-light) and
[what is not built yet](#not-built-yet).

Words used all through the chapter. A **mesh** is a shape made of triangles; a
**corner** (or vertex) is one of a triangle's points, and a **vertex colour** is a
colour stored at a corner. A **normal** is the direction a surface faces: light is
worked out from it. A **component** is a value attached to one thing of the game (an
entity), a **resource** is one value for the whole game ([Bevy in brief](bevy-in-brief.md)
explains both). The **vector unit** is the console's small processor that prepares
triangles, and the **graphics chip** paints them pixel by pixel; on a PC and in a
browser a software model of the graphics chip draws the same picture. These and
**baking**, **blob shadow**, **palette** and **video memory** are in the
[glossary](glossary.md).

What each part costs on a console, and whether it has run on one:

| Part | Cost on a console | Run on a real PlayStation 2 |
|---|---|---|
| Baked light | none per frame | yes (`dusk`) |
| `Ambient` and `Sun`s | a second vector-unit program, a little slower per triangle (82 cycles instead of 70) | yes (`dusk`) |
| `PointLight` | a few sums per lit mesh and light | **not measured on a console yet** |
| `BlobShadow` | 12 see-through triangles each | yes (`dusk`) |
| `BlobShadow::new(r).fitted()` | 9 to 25 floor look-ups instead of 1 | **not measured on a console yet** |
| `Sky` | next to nothing | yes (`dusk`) |
| `SkyPicture` | 17 to 65 KB of video memory, two or three sprites | **not run on a console yet** |

Run the two examples before you read on:

```sh
./x pc dusk --run        # or: ./x web dusk --run, ./x ps2 dusk --run
./x pc lantern --run
```

## Baked light

The best-looking light on a PlayStation 2 is the light that was worked out before the
game runs. The light a level stands in does not change, so paint it, or let Blender
work it out, and store it in the level's vertex colours. The console then shows those
colours exactly as they are: soft shadows, pools of lamp light, dark corners, in any
colours, at no cost per frame. This is how the console's own games lit their worlds. A
mesh that is shown this way is called **baked**, or *unlit*: no light of the game
touches it.

### In Blender: an Emission material

The rule is one node: **give the level's materials an Emission shader instead of the
Principled BSDF.**

1. Get colours onto the corners. Either paint them (Vertex Paint mode), or light the
   scene with any lights you like and bake: Render Properties → Cycles → Bake, Bake
   Type **Diffuse** or **Combined**, Output → Target **Active Color Attribute**.
2. Set up the material:

   | For | Set up the material like this |
   |---|---|
   | Painted or baked colours | **Color Attribute** → **Emission** (Color) → Material Output |
   | The same over a texture | **Image Texture** and **Color Attribute** into a **Mix** node (Color, Multiply, Factor 1) → **Emission** → Material Output |
   | A thing that glows in one colour (a lamp, a sign) | **Emission** with that colour |

3. Export as always, to `assets/levels/LVL_<name>.glb`
   ([From Blender to the PS2](BLENDER.md) has the exporter's settings; **Data → Mesh →
   Vertex Color → Use Vertex Color** must be **Active**, which exports the active colour
   attribute).

An Emission material looks the same in Blender's viewport as it will on the TV, whatever
lights the scene has: what you see is what is exported. Leave the Emission's Strength
at 1. Plugging the colour straight into the Material Output's Surface, with no shader
at all, does the same.

Light is stored per corner and blended across each triangle, so it is as fine as the
mesh. Where a shadow's edge or a pool of lamp light should show, cut the floor into
tiles of a metre or two. The paving of `dusk` is 256 squares of one metre, and that is
what makes the lamp's pool round.

Without the Emission shader (Color Attribute → Principled BSDF Base Color) the colours
are still used, but the game's lights shine on top of them. That is right for a painted
character or prop, and wrong for a level whose colours already are its light.

`examples/dusk` is a level made this way (`art/Yard.blend`). Its level file holds four
materials, and they show all three rows of the table:

```text
Paving    Emission: the paving texture times the colour attribute   (the floor)
Stone     Emission: the colour attribute                            (walls, platform, ramp, panel)
Glow      Emission: one colour, 1.0 / 0.78 / 0.4                    (the lamp's head)
Plaster   Principled BSDF, white                                    (the ball on the stand: lit)
```

### In code: nothing

Load the level and spawn it. There is no line about light:

From `examples/dusk/src/lib.rs`, lines 108-140:

```rust
fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let level = scenes
        .load_level("Yard", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Yard { level });
    // ...
}
```

- `load_level("Yard", ...)` reads the level `LVL_Yard` and, with it, its collision
  `COL_Yard`. Its textures go to the `Display`, its meshes into `Meshes`.
- `scenes.spawn(level, ...)` makes one entity per object of the level. A mesh whose
  material is an Emission shader gets a [`Mesh3d`](reference.md#mesh3d) with
  `unlit: true`, and that is all "baked" means in the game: the renderer shows the
  entity's colour times the corner colours times the texture, and skips every light.
- The last line keeps the level's handle in a resource of the example, for later.

### What the converter and the loader do

The path of "this material is baked", from Blender to the screen:

```text
Blender     Emission shader
   ↓ export
.glb        the material has a black base colour and an "emissiveFactor"
            (and an "emissiveTexture" if there is a picture)
   ↓ build: tools/gltf2scene.py, function convert (the loop over the materials)
.scn        the material's colour and texture are the emissive ones; its flag 1 (unlit) is set
   ↓ load: crates/bevy_ps2/src/scene.rs, Scenes::load_level
   ↓ spawn: SceneData::part
Mesh3d      unlit: true
```

The converter counts a material as baked only when its base colour is black and it has
no base colour texture, which is what an Emission shader alone exports as. It multiplies
the emission colour by the Emission's Strength and stops at 1. A material with the glTF
extension `KHR_materials_unlit` is baked too. Colours are stored the way a screen needs
them (function `screen_value`), so Blender's middle grey arrives as 128 and a painted
colour arrives as the same numbers you picked: `dusk` checks that its orange panel reads
back as exactly 220, 140, 60.

### A baked mesh made in code

A mesh made in code is baked by the same switch: set `unlit` on its `Mesh3d`. `lantern`
has no files at all; its level is boxes, each with its own shading painted per side:

From `examples/lantern/src/lib.rs`, lines 182-199:

```rust
    let shade = |share: u32| {
        let part = |v: u8| (v as u32 * share / 100) as u8;
        Color(part(colour.0), part(colour.1), part(colour.2))
    };
    // Two triangles a face: +x, −x, top, bottom, +z, −z.
    let faces = [
        shade(70),
        shade(55),
        colour,
        shade(40),
        shade(80),
        shade(50),
    ];
    let colours = faces.iter().flat_map(|face| [*face, *face]).collect();
    let mesh = meshes.add(Mesh::cuboid(high - low).with_face_colors(colours));
    let mut part = Mesh3d::new(mesh, Color(255, 255, 255));
    part.unlit = true;
    commands.spawn((part, Transform::from_translation((low + high) / 2.0)));
```

- `shade(70)` is the box's colour at 70 %: the sides are painted darker than the top by
  hand, which is the "light" of this level.
- `Mesh::cuboid(...).with_face_colors(colours)` gives each of the twelve triangles its
  colour. For a colour per corner instead (what Blender's vertex paint is), the method
  is `Mesh::with_corner_colors`, which takes one colour per position; no example calls
  it, because their painted levels come from Blender.
- `Mesh3d::new(mesh, Color(255, 255, 255))`: the entity's colour is multiplied in, and
  white leaves the painted colours as they are.
- `part.unlit = true` is the line that bakes it. Without it the boxes would be lit like
  the crates.

The lantern's flame is the "thing that glows in one colour" of the table above, in code:

From `examples/lantern/src/lib.rs`, lines 299-301:

```rust
    let flame = meshes.add(Mesh::sphere(0.15, 6, 8));
    let mut glow = Mesh3d::new(flame, Color(255, 220, 120));
    glow.unlit = true;
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Mesh3d::unlit` | `false` | Ignore every light and show the colour, the corner colours and the texture as they are |
| `Mesh::with_face_colors(Vec<Color>)` | | A colour per triangle of a mesh made in code |
| `Mesh::with_corner_colors(Vec<Color>)` | | A colour per corner (per position) of a mesh made in code |
| Emission shader (Blender) | | The material is baked: what Blender's viewport shows is what is exported. Leave its Strength at 1 |
| Exporter: Vertex Color → Use Vertex Color | must be "Active" | Exports the active colour attribute |

There is no Blender custom property for this: it is the material's Emission shader that
says so. [`LVL_<Name>`](blender/names.md#lvl_name-collections) says where a level's
collection goes.

### Try changing

Baked light is made in Blender, so the edits you can try without Blender are in
`lantern`, whose level is baked in code, and one in `dusk` that shows what baked light
does *not* react to. Run `./x pc lantern --run` to look and `./x pc lantern --test` for
the checks; `git checkout examples/lantern` puts the file back.

| Change | What you see | What the checks report |
|---|---|---|
| `lantern`, in `block`: delete `part.unlit = true;` | The level is no longer baked. The floor and the boxes are lit like the crates: dark blue under the moon, and the whole floor brightens with the lantern (a big mesh takes one amount of light) | 3 FAIL: "and the floor far below gets none", "the baked floor beside the lantern takes no light from it", "and on the next tread down, as a piece of its own"; 21 pass |
| `dusk`, in `main`: delete `.insert_resource(Ambient::new(SKY, GROUND))` | The yard, the lamp's pool and the panel are exactly as before: baked light does not depend on the game's lights. Only the balls and the crate change (they turn grey-white) | "a painted colour arrives unchanged" and the two paving checks still pass. 2 FAIL: "a white ball is orange on the side of the warm sun", "and blue on the side of the cool sun" |
| `lantern`, in `setup`: the floor's `Color(120, 130, 150),` to `Color(200, 60, 60),` | A red floor, with its sides in darker reds. The numbers you write are the numbers on screen | all 24 checks still pass |
| `lantern`, in `block`: `Mesh3d::new(mesh, Color(255, 255, 255))` to `Color(255, 128, 128)` | Every box keeps its red and loses half its green and blue: the entity's colour is multiplied into the painted ones | all 24 checks still pass |
| `lantern`, in `setup`: delete `glow.unlit = true;` | The flame is a lit ball like any other: shaded by the moon and by its own light, no longer one flat bright yellow | all 24 checks still pass |

![The lantern example with a dark blue floor, platform and stairs under the same sky](images/lighting/lantern-level-lit.png)
*`lantern` with `part.unlit = true;` deleted (the first row): the level is lit by the
weak moon and the night ambient instead of showing its painted colours. Compare with
the picture of [the example](lighting/examples.md#the-lantern-example).*

### Common mistakes

- **A baked level is lit twice, or too dark**: its material still has a Principled BSDF
  (Color Attribute → Base Color). The colours arrive, but the game's lights shine on top
  of them. Use an Emission shader.
- **An Emission colour added to a Principled BSDF does nothing**: the converter counts a
  material as baked only when its base colour is black and it has no base colour
  texture (`tools/gltf2scene.py`, function `convert`). Replace the Principled BSDF by
  the Emission shader; do not fill in the Principled BSDF's own Emission socket.
- **The level is one flat colour**: the painted colours were not exported. Set the
  exporter's **Use Vertex Color** to **Active**, and make the painted attribute the
  active one.
- **The level is brighter than in Blender, and flat where it should be bright**: the
  Emission's Strength is above 1. Every channel stops at 1.
- **A lamp's pool of light has corners, or a shadow's edge is a blur**: the floor's
  triangles are too big. Light is stored per corner: cut the floor into tiles.
- **A baked thing should be lit by a lantern and is not**: baked meshes take no light
  at all. Paint the lantern's pool into the level, and leave the moving things lit.

### Used in

Every example in which `.unlit` or `"emissiveFactor"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `.unlit` at `examples/cameras/src/lib.rs` line 207 | The character's hat is unlit, so it has one colour from every side |
| [`dusk`](lighting/examples.md#the-dusk-example) | `"emissiveFactor"` in `examples/dusk/assets/levels/LVL_Yard.glb` | The yard from Blender: three Emission materials (paving, stone, the lamp's glow) arrive baked |
| [`embers`](particles/examples.md#the-embers-example) | `.unlit` at `examples/embers/src/lib.rs` line 204 | A helper `unlit` that makes meshes shown in exactly their own colour, for checks that read colours back |
| [`fog`](effects/fog.md#the-fog-example) | `.unlit` at `examples/fog/src/lib.rs` line 116 | The ground is baked; the blocks on it are lit, and fog fades both |
| [`lantern`](lighting/examples.md#the-lantern-example) | `.unlit` at `examples/lantern/src/lib.rs` line 198 | Every box of the level is baked in code, and so is the lantern's flame |
| [`mist`](effects/fog.md#the-mist-example) | `.unlit` at `examples/mist/src/lib.rs` line 144 | The ground, the pond and the beacon are baked; the posts are lit |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | `.unlit` at `examples/mixes/src/lib.rs` line 112 | The same helper as in `embers`: exact colours for the blend checks |
| [`surfaces`](effects.md#the-surfaces-example) | `.unlit` at `examples/surfaces/src/lib.rs` line 452; `"emissiveFactor"` at `examples/surfaces/make-assets.py` line 214 | Checks that the water of its Blender level arrived baked |

### What it costs

- Console status: **run on a real PlayStation 2**. `dusk` (a level of 904 triangles,
  three things under coloured lights, two blob shadows and a sky: 1108 triangles in
  all) takes 4.5 ms a frame there.
- A baked mesh costs what a mesh under the white light costs: 70 cycles a triangle on
  the vector unit, and nothing per frame for the light itself.
- Light is stored per corner and blended across each triangle, so it is as fine as the
  mesh.
- Baked meshes are not touched by suns, the ambient or point lights. What moves cannot
  be baked: light it with [coloured lights](#coloured-lights-for-what-moves).
- On a console and on a PC, baked untextured surfaces are the same pixels; baked colour
  over a texture can differ by a step or two per channel.

## Coloured lights for what moves

The player, a ball or a door cannot be baked: they turn and travel, so they are lit
while the game runs. Without anything added, that light is one white
[`Light`](reference.md#light). Next to a level painted in orange and blue, a thing lit
in plain white looks pasted on. So instead of the one white light, moving things can be
lit by up to three coloured **suns** plus light from all around in two colours, one
from the sky above and one thrown back by the ground: the **ambient**.

### Switch them on: `Ambient`

One line switches every mesh that is not baked from the white light to coloured lights:

From `examples/dusk/src/lib.rs`, lines 99-100:

```rust
        // This line switches from the one white light to the level's coloured suns.
        .insert_resource(Ambient::new(SKY, GROUND))
```

with these two colours:

From `examples/dusk/src/lib.rs`, lines 44-46:

```rust
/// Light from all around: dusk blue from the sky, a little warmth back from the ground.
const SKY: Color = Color(50, 60, 110);
const GROUND: Color = Color(45, 32, 24);
```

`Ambient::new(sky, ground)` is the light that reaches every surface whatever it faces.
A surface that faces straight up gets the first colour, one that faces straight down
gets the second, and a wall gets halfway between. `Ambient::flat(color)` is the same
colour from every side.

The resource is also the switch. Without an `Ambient` the suns light nothing, the white
`Light` is used as before, and the second vector-unit program is never used.

### Suns from Blender

The simplest way to get suns is to place them in the level. `dusk` has no line of code
that makes a sun: its two come out of `LVL_Yard.glb`.

1. In the level's collection, add up to three lights of type **Sun** (Add → Light →
   Sun). Turn each to shine where you want; give it a **Color** and a **Strength**
   (1.0 is full brightness).
2. In the collection's exporter, tick **Include → Data → Punctual Lights**. It is off
   by default.

   ![The Collection tab of Blender's Properties editor: the Exporters panel with one glTF 2.0 exporter, its File Path, Format glTF Binary, and Custom Properties, Cameras and Punctual Lights ticked](images/blender/exporter.png)
   *The exporter of a collection, with Punctual Lights ticked. (Data → Lighting →
   Lighting Mode can be Standard or Unitless: the converter reads either.)*

3. Export, and insert an `Ambient` in the game. Each sun arrives as an entity with a
   [`Sun`](reference.md#sun) component when the level is spawned.

Pick the suns to match the baked light: a strong one where the level's main light comes
from, a weaker one of another colour from the other side, and moving things look as if
they belong.

What `dusk`'s level holds, and what arrives (the program prints the second part):

```text
In Blender                               In the game
Sun.Key    colour 1.0 / 0.25 / 0.05      Sun { color: Color(255, 137, 63), brightness: 1.0 }
           strength 1.0                  shines towards (0.80, -0.45, -0.40)
Sun.Fill   colour 0.2 / 0.35 / 1.0       Sun { color: Color(124, 160, 255), brightness: 0.8 }
           strength 0.6                  shines towards (-0.86, -0.37, -0.37)
```

The path of a sun:

```text
Blender     a Sun light: colour, strength, rotation
   ↓ export (Punctual Lights on)
.glb        a "KHR_lights_punctual" light of type "directional"
   ↓ build: tools/gltf2scene.py, function convert (the loop over the objects);
            sun_strength reads the strength whichever way the exporter wrote it,
            light_value stores colour and strength the way a screen needs them
.scn        an object of kind 3 with colour and strength
   ↓ spawn: crates/bevy_ps2/src/scene.rs, Scenes::spawn_under
Sun         on the object's entity; it shines along the entity's −z axis
```

Two things follow from `light_value`. Blender's numbers are amounts of light, and a
screen's numbers are not: Blender's colour 0.25 arrives as 137 of 255, and a strength
of 0.6 arrives as a `brightness` of 0.8. And only suns are carried over: a point light
or a spot light of the level becomes an empty object, and the build says so
(`light 'Name': only sun lights are used; this one is carried over as an empty`).

Without an `Ambient` a level's suns are not lost entirely: the white `Light` takes its
direction from the first sun of the level.

### A sun in code

Or spawn a sun yourself. It is a component beside a `Transform`, and it shines along
its entity's −z axis:

From `examples/lantern/src/lib.rs`, lines 272-279:

```rust
    // What moves is lit while the game runs: moonlight from one sun, and the lantern.
    commands.spawn((
        Sun {
            color: Color(120, 140, 255),
            brightness: 0.5,
        },
        Transform::default().looking_to(Vec3::new(-0.3, -1.0, -0.4), Vec3::Y),
    ));
```

- `Sun { color, brightness }`: a bluish light at half strength. `Sun::new(color)` is
  the same with brightness 1.
- `Transform::default().looking_to(direction, Vec3::Y)` turns the entity so that its
  −z axis points along `direction`: here mostly downwards, a little to the left and
  away from the camera. That is the way the light travels.
- A sun is an entity like any other: turn its `Transform` and the light turns, change
  its fields and the light changes, on the next frame.

### How the light adds up

For every corner of a lit mesh, the colour on screen is the mesh's colour times the sum
of the lights that reach it (function `light_on` in
`crates/bevy_ps2/src/render3d.rs` is the same sum in Rust; on a console the vector
unit's second program works it out):

```text
light = ambient: halfway between sky and ground, shifted towards sky the more the
                 surface faces up, towards ground the more it faces down
      + sun 1's colour x brightness x how squarely the surface faces it (0 if it faces away)
      + sun 2 ...
      + sun 3 ...
```

Each channel stops at full brightness. Over a texture, a channel can reach twice the
texture's own brightness. Things to know:

- Lit meshes should be smooth to show it well: `Mesh3d::new(mesh, color).smooth()`
  shades a round thing across its faces instead of each face flat.
- With more than three suns, the three brightest are used (function `coloured_lights`).
- Unlit (baked) meshes are not touched by suns or the ambient.
- Light is worked out at the corners of triangles; nothing casts a shadow (that is what
  [blob shadows](lighting/shadows-and-sky.md#blob-shadows) are for). There are no spot lights.
- Keep a lit mesh's scale the same along all three axes: the lighting assumes it.

The white ball on `dusk`'s stand shows the sum. The program prints what it reads from
the screen:

```text
the white ball: towards the warm sun (255, 174, 140), towards the cool sun (146, 177, 255)
the white ball's top (226, 184, 224)
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Ambient::new(sky, ground)` | | Light from above and from below; a wall gets halfway between |
| `Ambient::flat(color)` | | The same colour from every side |
| `Sun::color` | | The light's colour: white lights a surface in its own colour |
| `Sun::brightness` | 1 (`Sun::new(color)`) | 1 shows a surface that faces the sun in its full colour; more is brighter, up to full white |
| The sun's `Transform` | | Its direction: turn it and the light turns, on the next frame |
| A Sun light in Blender | strength 1.0 is full | Arrives as a `Sun` with Blender's colour and strength |

There is no Blender custom property for this: Sun lights are ordinary Blender lights in
the level's [`LVL_<Name>`](blender/names.md#lvl_name-collections) collection, exported with
**Punctual Lights** on. The `Ambient` is set in code.

### Try changing

Edits to `examples/dusk/src/lib.rs` (the first four) and to
`examples/lantern/src/lib.rs`. `./x pc dusk --run` to look, `./x pc dusk --test` for
the checks, `git checkout examples/dusk` to put it back.

| Change | What you see | What the checks report |
|---|---|---|
| `dusk`: delete `.insert_resource(Ambient::new(SKY, GROUND))` | One white light: the white ball, the small ball and the crate are grey-white, with no orange and no blue. The level does not change | 2 FAIL: "a white ball is orange on the side of the warm sun", "and blue on the side of the cool sun"; 21 pass |
| `dusk`: `Ambient::new(SKY, GROUND)` to `Ambient::flat(Color(0, 0, 0))` | No light from all around: the sides of the balls that face neither sun are black, and the orange and blue are stronger | the same 2 FAIL; 21 pass |
| `dusk`: take `.smooth()` off the ball's `Mesh3d` | The small ball is shaded face by face | all 23 checks still pass |
| `dusk`: the crate's `Color(235, 235, 235)` to `Color(255, 0, 0)` | A red crate shows only the red part of each light: bright towards the orange sun, dim towards the blue one | all 23 checks still pass |
| `lantern`: the sun's `brightness: 0.5,` to `2.0` | Strong moonlight on the ball and the crates; the baked level does not change | all 24 checks still pass |
| `lantern`: the sun's `looking_to(Vec3::new(-0.3, -1.0, -0.4), Vec3::Y)` to `looking_to(Vec3::new(0.0, 1.0, 0.0), Vec3::Z)` | The sun shines upwards: the tops of the ball and the crates go dark | all 24 checks still pass |
| `lantern`: delete `.insert_resource(Ambient::new(Color(36, 44, 84), Color(28, 24, 20)))` | One white light: the ball and the crates are grey-white, and the lantern lights nothing | 3 FAIL: "the lantern brightens the crate near it", "with its own warm colour", "a side that faces the lantern less gets less of it"; 21 pass |

![The dusk yard; the white ball on the stand is plain white and grey](images/lighting/dusk-white-light.png)
*`dusk` without its `Ambient` (the first row): one white light. Compare the white ball
with the picture at the top of the chapter.*

![The dusk yard; the white ball is orange on one side, blue on the other, and black between and below](images/lighting/dusk-no-ambient-colour.png)
*`dusk` with a black `Ambient` (the second row): the suns alone. What neither sun
reaches is black.*

### Common mistakes

- **The suns' colours do nothing; everything is lit in white**: the game has no
  `Ambient` resource. Insert one.
- **The camera or the suns are missing in the game**: the exporter's Include → Data →
  Cameras and Punctual Lights are off by default.
- **A ball looks like a cut gem**: it is flat-shaded. Add `.smooth()` to its `Mesh3d`.
- **The level does not change when a sun is turned**: it is baked, and that is the
  point. Only meshes that are not unlit take the suns.
- **A fourth sun does nothing**: three shine at once, the three brightest.
- **A lit thing is too bright on one side and odd on the others**: its scale differs
  along the axes. Apply the scale in Blender, or scale all three axes alike.
- **Moving things do not match the level**: the suns do not match the baked light. Put
  the strong sun where the painted light comes from, and take the ambient's two colours
  from the level's sky and floor.

### Used in

Every example in which `Ambient` or `Sun` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `Ambient` at `examples/city/src/lib.rs` line 204; `Sun` at line 206 | Daylight and one sun, for the figures and the cars |
| [`dusk`](lighting/examples.md#the-dusk-example) | `Ambient` at `examples/dusk/src/lib.rs` line 100; `Sun` at line 189 | A dusk-blue and warm-brown ambient; its checks read the two suns that came from Blender |
| [`fog`](effects/fog.md#the-fog-example) | `Ambient` at `examples/fog/src/lib.rs` line 148 | Inserts an `Ambient` part of the way through, to check that fog also fades meshes under coloured lights |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Ambient` at `examples/lantern/src/lib.rs` line 131; `Sun` at line 274 | A dark night ambient and one bluish sun spawned in code as moonlight; the switch its point light needs |
| [`mist`](effects/fog.md#the-mist-example) | `Ambient` at `examples/mist/src/lib.rs` line 114 | A bright, nearly white ambient and no sun: its posts are lit evenly from all around |

### What it costs

- Console status: **run on a real PlayStation 2**. Untextured surfaces are the same
  pixels on the console and a PC.
- Coloured lighting runs a second program on the vector unit: 82 cycles a triangle
  instead of 70, and only for the meshes it lights. Baked meshes and games without an
  `Ambient` keep the first program.
- Up to three suns shine at once; with more, the three brightest are used.
- The work per frame besides that is one job that reads the `Ambient` and the suns. It
  is put on the engine's list the first time an `Ambient` is inserted: a game without
  one has none of it.

## Point lights

A lantern, a torch, a fire: a light at a place that shines in all directions and fades
with distance. Suns cannot do that: a sun lights everything from the same side,
however far away. A `PointLight` lights the moving things near it.

**Not run on a console yet**: it passes on a PC and the web and compiles for the
console. It gives the vector unit the same inputs as suns do, so nothing new has to
agree there, but its cost per frame has not been measured.

### A lantern

Put a [`PointLight`](reference.md#pointlight) on any entity. The light is where the
entity's `Transform` is; make the entity a child of what carries it, or move it
yourself. In `lantern` it sits on the same entity as the small glowing ball:

From `examples/lantern/src/lib.rs`, lines 299-310:

```rust
    let flame = meshes.add(Mesh::sphere(0.15, 6, 8));
    let mut glow = Mesh3d::new(flame, Color(255, 220, 120));
    glow.unlit = true;
    commands.spawn((
        Lantern,
        glow,
        PointLight {
            brightness: 2.0,
            ..PointLight::new(Color(255, 170, 60), LANTERN_RANGE)
        },
        Transform::default(),
    ));
```

- `PointLight::new(Color(255, 170, 60), LANTERN_RANGE)`: a warm light that reaches
  `LANTERN_RANGE` metres (4 in this example), at brightness 1.
- `brightness: 2.0, ..` overrides the brightness: twice as strong right at the light.
- `glow` is the flame you see: a small baked ball. The light itself is not drawn; a
  `PointLight` without a mesh is a light from nowhere.
- `Lantern` is the example's own marker, so that its script can move this entity.

It lights what suns light: meshes that are not baked, and only once an
[`Ambient`](reference.md#ambient) resource exists. `lantern` inserts one for that
reason:

From `examples/lantern/src/lib.rs`, lines 130-131:

```rust
        // Coloured lights: a point light is one of them.
        .insert_resource(Ambient::new(Color(36, 44, 84), Color(28, 24, 20)))
```

The light a mesh takes is

```text
color x brightness x (1 - distance / range)²
```

arriving from the light's side: all of it right at the light, a quarter at half the
range, nothing at the range (function `falloff` in
`crates/bevy_ps2/src/render3d/point_light.rs`).

![The lantern is far away at the back; both crates are dark blue-grey](images/lighting/lantern-parked.png)
*`lantern`, frame 60: the lantern is parked far away, out of range of both crates.*

![The small yellow ball of the lantern is beside the right crate, whose side towards it is bright and warm; the left crate is as dark as before](images/lighting/lantern-ledge.png)
*Frame 80: the lantern is 1.7 m from the right crate. That crate is warm on the side
that faces the lantern; the crate on the left, out of range, is as it was; and so is the
baked floor right under the lantern.*

### How it works, and what follows from that

- The console's lit program knows three lights from a direction and light from all
  around; it has no light at a place. So each lit mesh gets **one** amount of light
  from a point light, worked out at the mesh's middle: the light arrives from the
  lantern's side at the strength its distance gives. A crate, a barrel or a character
  near a lantern looks right. **A big mesh looks wrong**: all of it brightens together
  and is lit from one side, with no pool of light on it. Keep lit meshes within about a
  third of the light's range across (under 1.7 m for a range of 5 m), and paint a
  lantern's pool of light into the [baked level](#baked-light).
- All point lights near a mesh are folded into one light for it: from where they are,
  weighed by brightness (function `fold`). Light from opposite sides, and a light
  inside the mesh itself (a torch in a character's hand), has no side: it is added to
  the light from all around, at half strength. Nothing pops as things move: no light
  ever takes another's place.
- That one light uses one of the three suns' places. **With three suns there is none
  left**, and point lights only add light from all around. Use two suns at most where
  point lights should show a direction.
- Baked (unlit) meshes take no light from it, like the level in `lantern`.
- A light with a `range` or a `brightness` of zero or less gives nothing and is left
  out (function `collect`).
- Point lights placed in Blender are not exported yet: spawn them in code, at a
  [marker](blender/names.md#marker-names-name-name001-name002)'s place, for one.

### Settings and defaults

| Setting | Default (`PointLight::new(color, range)`) | What it is |
|---|---|---|
| `color` | | The light's colour |
| `brightness` | 1 | Its strength right at the light: 1 shows a surface that faces it in its full colour; may be more |
| `range` | | The distance in metres at which it has faded to nothing; at half of it a quarter is left |

There is no Blender custom property for this: it is set in code.

### Try changing

Edits to `examples/lantern/src/lib.rs`. `./x pc lantern --run` to look,
`./x pc lantern --test` for the checks, `git checkout examples/lantern` to put it back.

| Change | What you see | What the checks report |
|---|---|---|
| The light's `brightness: 2.0,` to `0.0` | The lantern lights nothing; the flame still glows, because it is a baked mesh | 3 FAIL: "the lantern brightens the crate near it", "with its own warm colour", "a side that faces the lantern less gets less of it"; 21 pass |
| `const LANTERN_RANGE: f32 = 4.0;` to `8.0` | The near crate is brighter, and the far crate, 5.1 m away, is now in range and a little warmer | 1 FAIL: "the crate out of its range is as it was"; 23 pass |
| `const LANTERN_RANGE: f32 = 4.0;` to `1.0` | Nothing is lit: the crate's middle is 1.7 m away, out of range (function `fold` in `crates/bevy_ps2/src/render3d/point_light.rs` skips the light) | not run; by `fold`, the picture is the one of the first row |
| `PointLight::new(Color(255, 170, 60), ...)` to `Color(60, 170, 255)` | A cold blue light on the crate | 2 FAIL: "the lantern brightens the crate near it" (it measures red), "with its own warm colour"; 22 pass |
| Spawn two more `Sun`s (any dim colour) next to the first | Three suns leave no place for the lantern's direction: the crate gets brighter on all sides alike | 1 FAIL: "a side that faces the lantern less gets less of it"; 23 pass |
| Delete the `Ambient` line in `main` | No coloured lights, so no point light either | 3 FAIL, the same as in the first row |
| In `block`: delete `part.unlit = true;` | The floor is one big lit mesh: all of it brightens as the lantern comes near, with no pool of light | 3 FAIL, among them "the baked floor beside the lantern takes no light from it" |

![The lantern beside the right crate, which is brighter and more orange; the left crate is a little lighter than before](images/lighting/lantern-range-8.png)
*Frame 80 with a range of 8 m (the second row). Compare with the picture above.*

![The same scene with grey-white crates and ball, and no warm light on the right crate](images/lighting/lantern-no-ambient.png)
*Frame 80 without an `Ambient`: the white light is back, and the lantern is only a
yellow ball.*

### Common mistakes

- **The point light does nothing**: there is no `Ambient` resource, or the mesh is
  baked (`unlit`), or it is farther away than `range`. Distance is measured to the
  mesh's middle.
- **A wall or a floor brightens all over as the lantern comes near**: the mesh is too
  big for one amount of light. Bake big things, and paint the pool of light into them.
- **The lantern's light has no direction; things near it only get brighter all round**:
  the scene has three suns, or the light is inside the mesh's own ball, or two lights
  stand on opposite sides.
- **A light from Blender does not arrive**: point lights are not exported. The build
  prints `only sun lights are used` for it.

### Used in

Every example in which `PointLight` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`lantern`](lighting/examples.md#the-lantern-example) | `PointLight` at `examples/lantern/src/lib.rs` line 305 | A small ball carries a warm light of range 4 m to a crate; a second crate stays out of range, and the baked level takes none of it |

### What it costs

- Console status: **built for the console, not run on one yet**. Its cost per frame has
  not been measured.
- For every lit mesh in view, a distance for every point light in the scene, and a few
  sums for each one in reach. Lights out of range cost the distance only. A dozen
  lights and a few dozen lit meshes are what this is for.
- No new vector-unit program: the lit program and its inputs are the ones coloured
  lights always used.
- Its work is a job put on the engine's list when the first `PointLight` appears: a
  game without one has no code for it.
- No spot lights, and no light worked out per corner.

## Not built yet

- Point lights worked out per corner (a pool of light on a big mesh), and spot lights.
- Point lights placed in Blender: only Sun lights are exported.
- Several pictures side by side for a sky that does not repeat.
- Smooth (bilinear) textures on meshes: prepared for a measurement on a console, not
  offered.
- Shadows that things cast on each other.

See the [roadmap](ROADMAP.md). Four things that an older version of this page listed
here have been built since, and have chapters of their own:
[fog](effects/fog.md), [moving textures](effects/moving-textures.md),
additive and subtractive [blend modes](effects/blend-modes.md), and
[particles](particles.md). Each of them says what has been run on a console.

## Related chapters

- [From Blender to the PS2](BLENDER.md): collections, the exporter's settings, what the
  build prints.
- [Collision and movement](collision.md): the `COL_` floor that blob shadows lie on.
- [Fog, glows and moving textures](effects.md): fog in the horizon's colour, glows
  added to the picture.
- [Meshes and materials](models.md): `Mesh3d`, textures, see-through materials.
- [Testing a game](testing.md): checks that read the picture back.
- [Three platforms](PLATFORMS.md): what is the same pixel on a console and a PC.
- [Reference](reference.md): [`Light`](reference.md#light),
  [`Sun`](reference.md#sun), [`Ambient`](reference.md#ambient),
  [`PointLight`](reference.md#pointlight), [`BlobShadow`](reference.md#blobshadow),
  [`Sky`](reference.md#sky), [`SkyPicture`](reference.md#skypicture).
