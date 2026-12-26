# Light, shadows and sky

How to make a game look lit: light baked into the level in Blender, coloured lights for
what moves, a soft shadow under it, and a sky behind it all. Each part is independent;
add the ones you want. `examples/dusk` uses the first four and is the place to copy
from; `examples/lantern` has the newer three (a point light, a shadow that follows the
ground, a picture as the sky):

```sh
./x pc dusk --run        # or: ./x web dusk --run, ./x ps2 dusk --run
./x pc lantern --run
```

A game that adds none of this keeps what it had: one white [`Light`](reference.md#light)
and the [`ClearColor`](reference.md#clearcolor) as background.

| Want | Add | Cost on a console |
|---|---|---|
| A level lit the way you painted it | Emission materials in Blender; nothing in code | none per frame |
| Coloured light on moving things | `Ambient` (resource) and up to three `Sun`s | a second vector-unit program, a little slower per triangle |
| A lantern or torch that lights what is near it | `PointLight` (component) | a few sums per lit mesh and light; **not measured on a console yet** |
| Things that sit on the floor | `BlobShadow` (component) | 12 see-through triangles each |
| ... also on stairs and at ledges | `BlobShadow::new(r).fitted()` | 9 to 25 floor look-ups instead of 1; **not measured on a console yet** |
| A sky | `Sky` (resource) | next to nothing |
| A picture as the sky | `SkyPicture` (resource) | 17 to 65 KB of video memory, two or three sprites; **not run on a console yet** |

## 1. Bake the level's light in Blender

The light a level stands in does not change, so work it out once in Blender and store it
in the level's vertex colours. The console then shows it as it is, at no cost.

1. Paint the level's corners (Vertex Paint mode), or light the scene in Blender and bake
   it: Render Properties → Cycles → Bake, Bake Type **Diffuse**, Target **Active Color
   Attribute**.
2. Give the level's materials an **Emission** shader instead of the Principled BSDF:
   **Color Attribute → Emission → Material Output**. Over a texture: Image Texture and
   Color Attribute into a **Mix** node (Multiply), then Emission.
3. Export as always (`assets/levels/LVL_<name>.glb`) and load it as always:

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
}
```

Nothing else is needed: an Emission material arrives as an unlit mesh, shown exactly as
painted. Details and the other material set-ups are in
[From Blender to the PS2](#baked-light-the-blender-side).

Light is stored per corner, so it is as fine as the mesh. Where a shadow's edge or a
pool of lamp light should show, cut the floor into tiles of a metre or two.

For a mesh made in code, give it colours per corner and mark it unlit:

```rust
let mesh = meshes.add(Mesh::cube(1.0).with_corner_colors(colors));
let mut part = Mesh3d::new(mesh, Color(255, 255, 255));
part.unlit = true;
commands.spawn((part, Transform::default()));
```

## 2. Coloured lights for what moves

The player, a ball or a door cannot be baked; they are lit while the game runs. Insert
an `Ambient` and the game switches from the one white light to coloured ones:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // Light from all around: bluish from the sky above, brownish back from the ground.
    .insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)))
```

Then add up to three suns. The simplest way is to place **Sun** lights in the Blender
level, with a colour and a strength (1.0 is full): each arrives as a `Sun` entity when
the level loads. Or spawn them in code; a sun shines along its entity's −z axis:

```rust
commands.spawn((
    Sun::new(Color(255, 137, 63)),            // warm, low evening light
    Transform::default().looking_to(Vec3::new(0.8, -0.45, -0.4), Vec3::Y),
));
commands.spawn((
    Sun { color: Color(90, 120, 255), brightness: 0.5 },   // a weaker cool one from the other side
    Transform::default().looking_to(Vec3::new(-0.7, -0.3, 0.5), Vec3::Y),
));
```

Things to know:

- Lit meshes should be smooth to show it well: `Mesh3d::new(mesh, color).smooth()`.
- Match the suns to the baked light (the strong one where the level's main light comes
  from) and moving things look as if they belong.
- With more than three suns, the three brightest are used.
- Unlit (baked) meshes are not touched by suns or the ambient.
- Without an `Ambient`, `Sun`s do nothing and the white `Light` is used as before.
- A sun can be turned and recoloured while the game runs: change its `Transform` or its
  fields like any component.

### Point lights for moving things

**Not run on a console yet**: it passes on a PC and the web and compiles for the
console. It gives the vector unit the same inputs as suns do, so nothing new has to
agree there, but its cost per frame has not been measured.

A lantern, a torch, a fire: a light at a place, which fades with distance. Put a
`PointLight` on any entity (make it the child of what carries it):

```rust
commands.spawn((
    PointLight::new(Color(255, 170, 60), 5.0),   // warm, reaches 5 metres
    Transform::from_xyz(2.0, 1.0, 3.0),
));
```

It lights what suns light: meshes that are not baked, once an `Ambient` exists.
`brightness` (1 to start with, may be more) is its strength right at the light; at
half its `range` a quarter is left, at its `range` nothing.

How it works, and what follows from that:

- The console's lit program knows three lights from a direction and light from all
  around; it has no light at a place. So each lit mesh gets **one** amount of light
  from a point light, worked out at the mesh's middle: the light arrives from the
  lantern's side at the strength its distance gives. A crate, a barrel or a character
  near a lantern looks right. **A big mesh looks wrong**: all of it brightens together
  and is lit from one side, with no pool of light on it. Keep lit meshes within about a
  third of the light's range across (under 1.7 m for a range of 5 m), and paint a
  lantern's pool of light into the baked level.
- All point lights near a mesh are folded into one light for it: from where they are,
  weighed by brightness. Light from opposite sides, and a light inside the mesh itself
  (a torch in a character's hand), has no side: it is added to the light from all
  around, at half strength. Nothing pops as things move: no light ever takes another's
  place.
- That one light uses one of the three suns' places. **With three suns there is none
  left**, and point lights only add light from all around. Use two suns at most where
  point lights should show a direction.
- Baked (unlit) meshes take no light from it, like the level in `examples/lantern`.
- Cost: for every lit mesh in view, a distance and a few sums per point light in the
  scene. Lights out of range cost the distance only. A dozen lights and a few dozen
  lit meshes are what this is for.
- Point lights placed in Blender are not exported yet: spawn them in code (at a
  marker's place, for one).

## 3. A shadow under moving things

Add a `BlobShadow` to the entity; the number is the patch's radius in metres:

```rust
commands.spawn((
    Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
    BlobShadow::new(0.6),
    Transform::from_xyz(0.0, 2.0, 0.0),
));
```

The shadow lies on the floor straight below, found in the collision of the loaded level
(its `COL_` collection), tilts with a slope and fades as the thing rises. A game without
a level gives the floor's height itself:

```rust
BlobShadow { ground: Some(0.0), ..BlobShadow::new(0.6) }
```

`darkness` (0–255, 150 to start with) and `reach` (the height at which it has faded
away, 4 metres to start with) can be set the same way.

The patch is flat, so at the rim of a platform it sticks out into the air, and on
stairs it cuts through the steps. For things that walk such places, ask for a shadow
laid over the ground point by point:

```rust
BlobShadow::new(0.6).fitted()
```

**Not run on a console yet.** A fitted shadow looks the floor up under eight points of
its rim as well, and twice more along each of those eight spokes that has left the
floor under the middle. Then:

- on a change of slope (the foot of a ramp) it runs on across the crease;
- at a ledge it is cut off, and nothing hangs over the drop;
- on stairs it lies on each tread in a piece of its own, fainter the lower the tread;
  ground farther below the entity than `reach` gets none.

It is a setting and not the default because it asks more of the collision: 9 floor
look-ups on open ground and up to 25 at an edge, against 1. On open ground it draws 8
triangles instead of 12. On a PC, in `examples/lantern`'s level (10 collision
triangles), finding the ground for all shadows took, per frame (`FrameStats::profile`'s
`collect_micros`, which is about 1 µs with no shadow at all):

| Shadows | flat | fitted |
|---|---|---|
| 1 | 1 µs | 3 µs |
| 10 | 1 µs | 10 µs |
| 50 | 3 µs | 28 µs |

A console is some fifty to a hundred times slower at this (an estimate, not a
measurement), and a look-up costs more in
a level with more collision triangles to a 4 m square; the console's own numbers are
still to be measured. Give it to the player and a few things near the camera, and
leave the plain shadow on the rest.

What it cannot see: anything narrower than a quarter of its radius, and the exact line
of an edge. The shadow stops up to a quarter of its radius short of a ledge, and a
thing standing nearer to an edge than that loses the half of its shadow on that side.
Under a step down, the lower piece starts hidden under the upper floor, which must be
solid there.

## 4. A sky

Three colours: overhead, at the horizon, and below it (seen where the level ends).

```rust
.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)))
```

The colours follow the horizon as the camera looks up and down. Blender's world
background is not exported; pick the three colours to match yours. The sky stays level
when the camera rolls.

### A picture as the sky

**Not run on a console yet.** Hills, clouds, a skyline: a wide strip drawn over the
sky's colours, which slides sideways as the camera turns and comes round again.

1. Draw a strip whose left and right edges fit together, 256 texels wide and 64 or 128
   high, with at most 256 colours. Leave transparent what should show the `Sky`'s
   colours (the air above the hills). Put its horizon at its bottom edge.
2. Put it in `assets/` as a PNG (it becomes a `.qoi`), load it, and insert the resource:

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hills = display.load_image_asset("hills.qoi").expect("the sky picture");
    commands.insert_resource(SkyPicture::new(hills));
}
```

That is all. `SkyPicture::new` draws it at two screen pixels a texel, with its bottom
edge on the horizon, as many times round as comes nearest to the speed the world itself
turns at (five times for 256 texels and a 60° camera). The fields change that: `scale`,
`repeats`, and `horizon` (the row of the picture that lies on the horizon).

Things to know:

- **Size.** Video memory is 4 MB and the screen takes most of it. With a palette
  (at most 256 colours), measured in the chip's own blocks:

  | Picture | Video memory | On screen at scale 2 |
  |---|---|---|
  | 256x64 | 17 KB | 512x128 pixels |
  | 256x128 | 33 KB | 512x256 pixels |
  | 512x128 | 65 KB | 1024x256 pixels |

  Without a palette each is four times that. **256x128 at scale 2 is the size to start
  with**; 256x64 if the camera never looks up.
- **Scale 2, or 1; always a whole number.** Textures are read at the nearest texel.
  With a whole number of screen pixels to a texel, and a strip that moves by whole
  pixels, that is exact: nothing shimmers or crawls as the camera turns. Scale 2 also
  makes every line two rows thick, which a TV's interlaced picture needs to hold still.
- **It is a flat strip, not a sky box.** It moves at one speed across the whole screen:
  right in the middle, a little slow towards the sides. With `repeats` given by hand
  the sky can also turn faster or slower than the world (a whole turn of a 60° camera
  is 2612 pixels; `repeats x width x scale` is what the picture moves). It follows the
  horizon up and down like the `Sky`'s colours, and stays level when the camera rolls.
- **Order.** It is drawn before anything 3D, without depth, over the `Sky` (or the
  `ClearColor`): two or three sprites. Nothing lights it.
- From Blender: nothing. The world background is not exported.

With [fog](effects.md#fog) in the horizon's colour, the far end of a level fades into
the sky instead of ending at an edge.

## Checking it

A lit game can check its light like anything else ([Testing a game](testing.md)):
`examples/dusk` reads pixels back and checks that the ball is warm on the side of the
warm sun, that the painted panel has exactly its painted colour, and that the floor
gets darker where a shadow falls on it. `examples/lantern` checks that the sky
picture's texels are on screen exactly and slide by whole pixels, that a fitted shadow
is on the platform and not in the air past its ledge, and that a lantern brightens the
crate beside it and leaves the one out of range alone.

On a console and on a PC the sky, baked untextured surfaces, lit meshes and shadows come
out as the same pixels. Baked colour over a texture can differ by a step or two per
channel ([Three platforms](PLATFORMS.md)).

## Not there yet

Additive and subtractive blending, particles as an engine feature, fog, scrolling
textures (water, lava), smooth (bilinear) textures on meshes, point lights worked out
per corner and spot lights, point lights from Blender. See the [roadmap](ROADMAP.md).

(Fog and scrolling textures work on a PC and on the web, and on a console go to the
vector unit with two programs of their own, but have not been run on a console: see
[Effects](effects.md#fog) and `examples/fog`. Fog has a colour, a start and an end,
in metres from the camera; it fades every lit and baked mesh, not the sky.)

## Baked light: the Blender side

The best-looking light on a PS2 is the light that was worked out before the game runs.
Paint it, or bake it, into the level's **vertex colours** in Blender, and the console
shows it as it is: soft shadows, pools of lamp light, dark corners, in any colours, at
no cost per frame. This is how the console's own games lit their worlds.

The rule is one node: **give the material an Emission shader instead of the Principled
BSDF.**

| For | Set up the material like this |
|---|---|
| Painted or baked colours | **Color Attribute** → **Emission** (Color) → Material Output |
| The same over a texture | **Image Texture** and **Color Attribute** into a **Mix** node (Color, Multiply, Factor 1) → **Emission** → Material Output |
| A thing that glows in one colour (a lamp, a sign) | **Emission** with that colour |

An Emission material looks the same in Blender's viewport as it will on the TV, whatever
lights the scene has: what you see is what is exported. (Leave the Emission's Strength
at 1.) Plugging the colour straight into the Material Output's Surface, with no shader
at all, does the same.

To get colours onto the corners: paint them (Vertex Paint mode), or light the scene
with any lights you like and bake: Render Properties → Cycles → Bake, Bake Type
**Diffuse** or **Combined**, Output → Target **Active Color Attribute**. Light is stored
per corner and blended across each triangle, so it is as fine as the mesh: cut a floor
into tiles of a metre or two where a shadow or a pool of light should show.

Without the Emission shader (Color Attribute → Principled BSDF Base Color) the colours
are still used, but the game's lights shine on top of them. That is right for a painted
character or prop, and wrong for a level whose colours already are its light.

`examples/dusk` is a level made this way (`art/Yard.blend`).

## Coloured lights: the Blender side

What moves through a baked level (the player, a ball, a door) cannot be baked: it is lit
while the game runs. Place up to three **Sun** lights in the level, give each a colour
and a strength (1.0 is full brightness), and switch coloured lighting on in the game
with one line that also says what light comes from all around, from the sky above and
back from the ground below:

```rust
app.insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)));
```

Pick the suns to match the baked light: a strong one where the level's main light comes
from, a weaker one of another colour from the other side, and things will look as if
they belong. Without that line the game keeps its one white light, which takes only its
direction from the first sun. (The exporter's Data → Lighting → Lighting Mode can be
Standard or Unitless: the converter reads either.)

A `BlobShadow` on the moving things (see the [reference](reference.md#blobshadow))
finishes the picture: it lies on the level's `COL_` floor. Blender's world background is
not exported; give the game a [`Sky`](reference.md#sky) in the colours of yours.

## The features of this chapter, one by one

### Baked light

#### What it is

The light a level stands in does not change, so it is worked out once in Blender and
stored in the level's vertex colours. The console then shows those colours exactly as
painted: soft shadows, pools of lamp light, dark corners, in any colours, at no cost per
frame. A texture is multiplied in.

#### Turn it on

In Blender, give the level's materials an **Emission** shader instead of the Principled
BSDF. Such a material arrives as an unlit mesh; nothing is needed in code. For a mesh
made in code, set [`Mesh3d::unlit`](reference.md#mesh3d).

#### Smallest example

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

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Mesh3d::unlit` | `false` | Ignore every light and show the colour, the corner colours and the texture as they are |
| `Mesh::with_corner_colors(Vec<Color>)` | | A colour per corner of a mesh made in code |
| Emission shader (Blender) | | The material is baked: what Blender's viewport shows is what is exported. Leave its Strength at 1 |
| Exporter: Vertex Color → Use Vertex Color | must be "Active" | Exports the active colour attribute |

#### Blender properties

None: it is the material's Emission shader that says so, not a custom property. See
[`LVL_<Name>`](BLENDER.md#lvl_name-collections) for where a level's collection goes.

#### Example program

- [`dusk`](#the-dusk-example): a yard whose materials are Emission shaders: a lamp's
  warm pool on the paving, the dark foot of the walls, the paving texture multiplied in.
- [`lantern`](#the-lantern-example): a baked level made in code, which takes no light
  from the point light beside it.

#### Used in

Every example in which `.unlit` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`cameras`](camera.md#the-cameras-example) | `.unlit` at `examples/cameras/src/lib.rs` line 207 |  |
| [`embers`](particles.md#the-embers-example) | `.unlit` at `examples/embers/src/lib.rs` line 204 |  |
| [`fog`](effects.md#the-fog-example) | `.unlit` at `examples/fog/src/lib.rs` line 116 |  |
| [`lantern`](#the-lantern-example) | `.unlit` at `examples/lantern/src/lib.rs` line 198 |  |
| [`mist`](effects.md#the-mist-example) | `.unlit` at `examples/mist/src/lib.rs` line 144 |  |
| [`mixes`](effects.md#the-mixes-example) | `.unlit` at `examples/mixes/src/lib.rs` line 112 |  |
| `surfaces` | `.unlit` at `examples/surfaces/src/lib.rs` line 452 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**. `dusk` (a baked level of 900
  triangles, three things under coloured lights, two blob shadows, a sky) takes 4.5 ms a
  frame there.
- A baked mesh costs what a mesh under the white light costs: 70 cycles a triangle on
  the vector unit, and nothing per frame for the light itself.
- Light is stored per corner and blended across each triangle, so it is as fine as the
  mesh: cut a floor into tiles of a metre or two where a shadow's edge should show.
- Baked meshes are not touched by suns, the ambient or point lights. What moves cannot
  be baked: light it with [coloured lights](#coloured-lights-for-what-moves).
- On a console and on a PC, baked untextured surfaces are the same pixels; baked colour
  over a texture can differ by a step or two per channel.

#### Guide and reference

- Guide: [Light, shadows and sky: 1. Bake the level's light in Blender](#1-bake-the-levels-light-in-blender),
  [From Blender to the PS2: Baked light](#baked-light-the-blender-side)
- Reference: [`Mesh3d`](reference.md#mesh3d), [`Mesh`](reference.md#mesh),
  [`Light`](reference.md#light)
- Related features: [Coloured lights for what moves](#coloured-lights-for-what-moves),
  [Materials](models.md#materials), [Blob shadows](#blob-shadows)

### Coloured lights for what moves

#### What it is

The player, a ball or a door cannot be baked: they are lit while the game runs. Instead
of the one white light, they can be lit by up to three coloured suns plus light from all
around in two colours, one from the sky above and one thrown back by the ground.

#### Turn it on

Insert the [`Ambient`](reference.md#ambient) resource. That switches every mesh that
is not unlit from the white [`Light`](reference.md#light) to coloured lights. Then
add [`Sun`](reference.md#sun)s: Sun lights placed in the Blender level arrive as
`Sun` entities, or spawn them in code. Without an `Ambient` nothing changes and the
second vector-unit program is never used.

#### Smallest example

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // Bluish from the sky above, brownish back from the ground.
    .insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)))

// A warm, low evening sun; it shines along its entity's −z axis.
commands.spawn((
    Sun::new(Color(255, 137, 63)),
    Transform::default().looking_to(Vec3::new(0.8, -0.45, -0.4), Vec3::Y),
));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Ambient::new(sky, ground)` | | Light from above and from below; a wall gets halfway between |
| `Ambient::flat(color)` | | The same colour from every side |
| `Sun::color` | | The light's colour: white lights a surface in its own colour |
| `Sun::brightness` | 1 (`Sun::new(color)`) | 1 shows a surface that faces the sun in its full colour; more is brighter, up to full white |
| The sun's `Transform` | | Its direction: turn it and the light turns, on the next frame |
| A Sun light in Blender | strength 1.0 is full | Arrives as a `Sun` with Blender's colour and strength |

#### Blender properties

None: Sun lights are ordinary Blender lights in the level's
[`LVL_<Name>`](BLENDER.md#lvl_name-collections) collection, exported with **Punctual Lights** on.
The `Ambient` is set in code.

#### Example program

- [`dusk`](#the-dusk-example): two suns from Blender (a low orange one, a weaker blue
  one) and a sky-and-ground ambient on a ball and a crate in a baked yard.
- [`lantern`](#the-lantern-example): a sun spawned in code, with a point light.
- [`fog`](effects.md#the-fog-example): fogged blocks under coloured lights.

#### Used in

Every example in which `Ambient` or `Sun` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](#the-dusk-example) | `Ambient` at `examples/dusk/src/lib.rs` line 100; `Sun` at line 189 |  |
| [`fog`](effects.md#the-fog-example) | `Ambient` at `examples/fog/src/lib.rs` line 148 |  |
| [`lantern`](#the-lantern-example) | `Ambient` at `examples/lantern/src/lib.rs` line 131; `Sun` at line 274 |  |
| [`mist`](effects.md#the-mist-example) | `Ambient` at `examples/mist/src/lib.rs` line 114 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**. Untextured surfaces are the same
  pixels on the console and a PC.
- Coloured lighting runs a second program on the vector unit: 82 cycles a triangle
  instead of 70, and only for the meshes it lights.
- Up to three suns shine at once; with more, the three brightest are used.
- Unlit (baked) meshes are not touched. Lit meshes should be smooth to show it well.
- Light is worked out at the corners of triangles; nothing casts a shadow (see
  [Blob shadows](#blob-shadows)). No spot lights.
- Keep a lit mesh's scale the same along all three axes.

#### Guide and reference

- Guide: [Light, shadows and sky: 2. Coloured lights for what moves](#2-coloured-lights-for-what-moves),
  [From Blender to the PS2: Coloured lights](#coloured-lights-the-blender-side)
- Reference: [`Ambient`](reference.md#ambient), [`Sun`](reference.md#sun),
  [`Light`](reference.md#light), [`Mesh3d`](reference.md#mesh3d)
- Related features: [Baked light](#baked-light), [Point lights](#point-lights),
  [Blob shadows](#blob-shadows), [A sky](#a-sky)

### Blob shadows

#### What it is

A soft, round, dark patch on the ground under an entity: the cheapest shadow there is,
and enough to make a moving thing sit in the world. It lies on the floor straight below,
tilts with a slope and fades as the thing rises. A *fitted* shadow also follows stairs
and is cut off at a ledge.

#### Turn it on

Add a [`BlobShadow`](reference.md#blobshadow) to the entity. Its work is a job
enlisted when the first one appears: a game without one has no code for it. The floor is
found in the collision of the levels loaded with `Scenes::load_level`, or give its
height yourself.

#### Smallest example

```rust
commands.spawn((
    Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
    BlobShadow::new(0.6),                 // the patch's radius in metres
    Transform::from_xyz(0.0, 2.0, 0.0),
));

// In a game without a level: a flat floor at height 0.
BlobShadow { ground: Some(0.0), ..BlobShadow::new(0.6) }
```

#### Settings and defaults

| Setting | Default (`BlobShadow::new(radius)`) | What it is |
|---|---|---|
| `radius` | | The patch's radius in metres |
| `darkness` | 150 | How dark its middle is: 0 nothing, 255 black. It fades to nothing at the rim |
| `reach` | 4 | The height above the ground, in metres, at which the shadow has faded away |
| `ground` | `None` | `None`: the floor is found in the level's collision. `Some(height)`: a flat floor at that height |
| `fitted` (`.fitted()`) | `false` | Lay the patch over the ground point by point: stairs, ledges, a change of slope. Does nothing with a `ground` given |

#### Blender properties

None: this is set in code. The floor it lies on is the level's
[`COL_<Name>`](BLENDER.md#col_name-collections) collection.

#### Example program

- [`dusk`](#the-dusk-example): a ball and a crate with shadows on the floor, a
  platform and the ramp up to it, fainter the higher they are.
- [`lantern`](#the-lantern-example): a fitted shadow that is cut off at a platform's
  edge and lies on two treads of a stair in two pieces.

#### Used in

Every example in which `BlobShadow` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](#the-dusk-example) | `BlobShadow` at `examples/dusk/src/lib.rs` line 125 |  |
| [`gleamway`](examples/gleamway.md) | `BlobShadow` at `examples/gleamway/src/world.rs` line 324 |  |
| [`lantern`](#the-lantern-example) | `BlobShadow` at `examples/lantern/src/lib.rs` line 285 |  |
| [`mist`](effects.md#the-mist-example) | `BlobShadow` at `examples/mist/src/lib.rs` line 155 |  |

#### Cost and limits

- Console status: the plain shadow is **run on a real PlayStation 2** (`dusk`). The
  fitted shadow is **built for the console, not run on one yet**.
- A plain shadow is one floor look-up and twelve see-through triangles on the main CPU;
  the first one in a frame makes the vector unit finish its queue early. A dozen are
  cheap, hundreds are not what this is for.
- A fitted shadow is 9 floor look-ups on open ground and up to 25 at an edge. Give it to
  the player and a few things near the camera.
- A plain patch is flat: at the rim of a platform part of it hangs in the air, and on
  stairs it cuts through the steps. Over a hole there is no shadow.
- A fitted shadow misses what is narrower than a quarter of its radius, and stops up to
  that far short of an edge.
- It is always round and always straight below: it does not follow the suns.

#### Guide and reference

- Guide: [Light, shadows and sky: 3. A shadow under moving things](#3-a-shadow-under-moving-things)
- Reference: [`BlobShadow`](reference.md#blobshadow),
  [`Collision`](reference.md#collision), [`Scenes`](reference.md#scenes)
- Related features: [Coloured lights for what moves](#coloured-lights-for-what-moves),
  [Level collision from Blender](collision.md#level-collision-from-blender), [Fog by distance](effects.md#fog-by-distance)

### A sky

#### What it is

A background behind everything 3D, in three colours: overhead, at the horizon, and below
it (seen where the level ends). The colours stay with the horizon as the camera looks up
and down. A `SkyPicture` adds a wide strip of hills, clouds or a skyline over them,
which slides sideways as the camera turns.

#### Turn it on

Insert the [`Sky`](reference.md#sky) resource; without it the background is the
[`ClearColor`](reference.md#clearcolor). For a picture, insert a
[`SkyPicture`](reference.md#skypicture) too. Each is a job enlisted when the resource
is first inserted: a game without them has none of their code.

#### Smallest example

```rust
// Night overhead, the last orange at the horizon, dark land below.
app.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)));

// A picture over the sky's colours.
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hills = display.load_image_asset("hills.qoi").expect("the sky picture");
    commands.insert_resource(SkyPicture::new(hills));
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Sky::top` | | Straight overhead, and everything higher than 30° above the horizon |
| `Sky::horizon` | | At the horizon. Most of what a camera that looks a little down sees: pick it for the mood |
| `Sky::below` | | From a little under the horizon downwards |
| `SkyPicture::texture` | | The strip; its left and right edges should fit together. Transparent texels show the sky's colours |
| `SkyPicture::scale` | 2 | Screen pixels per texel, a whole number |
| `SkyPicture::repeats` | `None` | How many times the picture is seen in a full turn. `None`: the whole number nearest the speed the world turns at (5 for 256 texels at scale 2 and a 60° camera) |
| `SkyPicture::horizon` | `None` | The row of the picture, in texels from its top, that lies on the horizon. `None`: its bottom edge |

#### Blender properties

None: this is set in code. Blender's world background is not exported; pick the three
colours to match yours.

#### Example program

- [`dusk`](#the-dusk-example): night blue overhead, the last orange at the horizon.
- [`lantern`](#the-lantern-example): a 256x64 strip of hills, stars and a tower as a
  `SkyPicture`, which comes round five times in a full turn.
- [`mist`](effects.md#the-mist-example): a sky whose horizon is the fog's colour.

#### Used in

Every example in which `Sky` or `SkyPicture` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](#the-dusk-example) | `Sky` at `examples/dusk/src/lib.rs` line 98 |  |
| [`lantern`](#the-lantern-example) | `Sky` at `examples/lantern/src/lib.rs` line 129; `SkyPicture` at line 232 |  |
| [`mist`](effects.md#the-mist-example) | `Sky` at `examples/mist/src/lib.rs` line 112 |  |

#### Cost and limits

- Console status: the `Sky` is **run on a real PlayStation 2** (`dusk`), with the same
  pixels as on a PC. The `SkyPicture` is **built for the console, not run on one yet**.
- The sky is five shaded bands drawn first, without depth: a dozen triangles, whatever
  the level. The picture is two or three sprites.
- A picture takes video memory: with a palette, 256x64 is 17 KB, 256x128 33 KB,
  512x128 65 KB; without a palette four times that. 256x128 at scale 2 is the size to
  start with.
- The picture is a flat strip, not a sky box: it turns at one speed across the screen.
- The horizon stays level when the camera rolls. Nothing lights the sky, and
  [fog](effects.md#fog-by-distance) does not fade it.

#### Guide and reference

- Guide: [Light, shadows and sky: 4. A sky](#4-a-sky),
  [A picture as the sky](#a-picture-as-the-sky)
- Reference: [`Sky`](reference.md#sky), [`SkyPicture`](reference.md#skypicture),
  [`ClearColor`](reference.md#clearcolor)
- Related features: [Fog by distance](effects.md#fog-by-distance),
  [Coloured lights for what moves](#coloured-lights-for-what-moves), [Sprites](2d.md#sprites)

### Point lights

#### What it is

A lantern, a torch, a fire: a light at a place that shines in all directions and fades
with distance. It lights the moving things near it. Each lit mesh takes **one** amount
of light from it, worked out at the mesh's middle, so it is right for crates, barrels
and characters and wrong for big meshes.

#### Turn it on

Put a [`PointLight`](reference.md#pointlight) on any entity (make it the child of
what carries it). It lights what suns light: meshes that are not unlit, and only once an
[`Ambient`](reference.md#ambient) resource exists. Its work is a job enlisted when
the first `PointLight` appears: a game without one has no code for it.

#### Smallest example

```rust
app.insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)));

commands.spawn((
    PointLight::new(Color(255, 170, 60), 5.0),   // warm, reaches 5 metres
    Transform::from_xyz(2.0, 1.0, 3.0),
));
```

#### Settings and defaults

| Setting | Default (`PointLight::new(color, range)`) | What it is |
|---|---|---|
| `color` | | The light's colour |
| `brightness` | 1 | Its strength right at the light: 1 shows a surface that faces it in its full colour; may be more |
| `range` | | The distance in metres at which it has faded to nothing; at half of it a quarter is left |

The light a mesh takes is `color x brightness x (1 - distance / range)²`, arriving from
the light's side.

#### Blender properties

None: this is set in code. Point lights placed in Blender are not exported yet: spawn
one at a [marker](BLENDER.md#marker-names-name-name001-name002)'s place.

#### Example program

- [`lantern`](#the-lantern-example): a small ball carries a `PointLight`; the crate
  near it is warm on the side that faces it, the crate out of range is left alone, and
  the baked level takes no light from it.

#### Used in

Every example in which `PointLight` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`lantern`](#the-lantern-example) | `PointLight` at `examples/lantern/src/lib.rs` line 305 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. It gives the vector
  unit the same inputs as suns do, but its cost per frame has not been measured.
- Cost: for every lit mesh in view, a distance for every point light and a few sums for
  each one in reach. A dozen lights and a few dozen lit meshes are what this is for.
- A big mesh brightens all over, with no pool of light on it. Keep lit meshes within
  about a third of the light's range across (under 1.7 m for a range of 5 m), and paint
  a lantern's pool of light into the [baked level](#baked-light).
- All point lights near a mesh are folded into one light, which uses one of the three
  suns' places. With three suns there is none left, and point lights only add light
  from all around: use two suns at most.
- Lights on opposite sides, and a light inside the mesh itself, have no side: they are
  added to the light from all around at half strength.
- No spot lights, and no light worked out per corner.

#### Guide and reference

- Guide: [Light, shadows and sky: Point lights for moving things](#point-lights-for-moving-things)
- Reference: [`PointLight`](reference.md#pointlight),
  [`Ambient`](reference.md#ambient), [`Sun`](reference.md#sun)
- Related features: [Coloured lights for what moves](#coloured-lights-for-what-moves),
  [Baked light](#baked-light), [Blend modes: glow and shade](effects.md#blend-modes-glow-and-shade)

## The examples of this chapter

### The `dusk` example

#### What it shows

A walled yard at dusk from Blender: light baked into the level's vertex colours, two
coloured suns and a sky-and-ground ambient on what moves, blob shadows on the floor under
it, and a sky.

#### Picture

![The example dusk on screen](images/examples/dusk.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc dusk --run` |
| In a browser | `./x web dusk --run` |
| On a console | `./x ps2 dusk --release --run` |
| Its checks | `./x pc dusk --test`, `./x web dusk --test`, `./x ps2 dusk --release --test` |

#### Controls

None: it runs by itself: the ball circles the yard on its own.

#### What it checks

23 checks in a run on a PC (`./x pc dusk --test`); the program prints each with `ok` or
`FAIL`:

- the yard is drawn
- the level's collision came with it
- the level's two suns arrived
- one sun is warm and one is cool
- the warm sun has Blender's colour and full strength
- the cool sun is blue and weaker
- a white ball is orange on the side of the warm sun
- and blue on the side of the cool sun
- the top of the ball is lit by the sky
- a painted colour arrives unchanged
- the lamp's pool of light is painted on the paving
- far from the lamp the paving is dusk blue
- the sky glows at the horizon
- and turns to night above it
- a row of sky is one colour from side to side
- two things have a shadow
- the ball is over the paving
- the ball's way leads over the platform
- the ball is over the platform
- the ball's shadow darkened the paving under it
- the shadow lies on the platform when the ball is over it
- a shadow keeps its colour's balance: it only darkens
- paving that nothing passes over is the same picture both times

The source has 24 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 137 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 110; `SceneId` at line 64 |
| [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections) | the file `assets/levels/LVL_Yard.glb` |
| [`COL_<Name>` collections](BLENDER.md#col_name-collections) | the file `assets/collision/COL_Yard.glb` |
| [Assets by name](assets.md#assets-by-name) | the file `assets/collision/COL_Yard.glb` |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 413 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 96 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `.ground` at `src/lib.rs` line 152 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 184 |
| [The `SpawnPoint` property](levels.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Yard.glb` |
| [Coloured lights for what moves](#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 100; `Sun` at line 189 |
| [Blob shadows](#blob-shadows) | `BlobShadow` at `src/lib.rs` line 125 |
| [A sky](#a-sky) | `Sky` at `src/lib.rs` line 98 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 124; `Camera3d` at line 188 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 80 |
- **Engine types:** [`Ambient`](reference.md#ambient),
  [`BlobShadow`](reference.md#blobshadow), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`SceneId`](reference.md#sceneid), [`Scenes`](reference.md#scenes),
  [`Sky`](reference.md#sky), [`Sun`](reference.md#sun),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/dusk/assets/`, exported from `art/Yard.blend` ([From
  Blender to the PS2](BLENDER.md)). The build converts them ([Assets and file
  names](assets.md)).

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/dusk/src/lib.rs`; `assets/` holds the yard and its collision; `art/Yard.blend`
is the source.

#### See also

- Guide: [Light, shadows and sky](lighting.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `lantern` example

#### What it shows

A night walk made in code: a picture as the sky that slides as the camera turns, a shadow
that is cut off at a ledge and goes down stairs in pieces, and a lantern that lights the
crate beside it.

#### Picture

![The example lantern on screen](images/examples/lantern.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc lantern --run` |
| In a browser | `./x web lantern --run` |
| On a console | `./x ps2 lantern --release --run` |
| Its checks | `./x pc lantern --test`, `./x web lantern --test`, `./x ps2 lantern --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

24 checks (`./x pc lantern --test`); the program prints each with `ok` or `FAIL`:

- the level is drawn
- a 256x64 picture with a palette takes 17 KB of video memory
- the samples cover hills and clear sky
- every solid texel is on screen exactly, two pixels to a texel
- the middle of the picture is in the middle of the screen
- between the stars the sky's own colours show through
- above the strip there is only the sky
- turning the camera slides the picture by whole pixels
- and that is a different part of the picture
- a fifth of a turn on, the picture has come round
- the ball is over the platform
- its shadow lies on the platform
- nothing of it hangs in the air past the ledge
- and the floor far below gets none
- the lantern brightens the crate near it
- with its own warm colour
- the crate out of its range is as it was
- a side that faces the lantern less gets less of it
- the baked floor beside the lantern takes no light from it
- the ball is on the top tread
- its shadow lies on the top tread
- and on the next tread down, as a piece of its own
- the tread beyond its rim is as it was
- the platform is as it was now that the ball has left it

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 318 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 218; `SceneId` at line 113 |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 698 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 127 |
| [World to screen and screen to world](camera.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 439; `View` at line 413 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 270; `.ground` at line 573 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 412 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 418 |
| [Baked light](#baked-light) | `.unlit` at `src/lib.rs` line 198 |
| [Coloured lights for what moves](#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 131; `Sun` at line 274 |
| [Blob shadows](#blob-shadows) | `BlobShadow` at `src/lib.rs` line 285 |
| [A sky](#a-sky) | `Sky` at `src/lib.rs` line 129; `SkyPicture` at line 232 |
| [Point lights](#point-lights) | `PointLight` at `src/lib.rs` line 305 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 197; `Camera3d` at line 312 |
| [Materials](models.md#materials) | `.unlit` at `src/lib.rs` line 198 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 121 |
- **Engine types:** [`Ambient`](reference.md#ambient),
  [`BlobShadow`](reference.md#blobshadow), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Collision`](reference.md#collision),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`Image`](reference.md#image),
  [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`PointLight`](reference.md#pointlight),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Sky`](reference.md#sky),
  [`SkyPicture`](reference.md#skypicture), [`Sun`](reference.md#sun),
  [`Text`](reference.md#text), [`View`](reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/lantern/src/lib.rs`.

#### See also

- Guide: [A picture as the sky](#a-picture-as-the-sky)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
